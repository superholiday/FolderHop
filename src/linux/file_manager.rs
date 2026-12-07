use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use x11rb::protocol::xproto::Window;
use x11rb::rust_connection::RustConnection;

use crate::linux::log;
use crate::linux::x11_util::{
    get_client_list_stacking, get_window_pid, get_window_title, get_window_types, get_wm_class,
    X11Atoms,
};
use crate::linux_logic::{
    classify_file_manager, extract_basename_hint_from_title, extract_path_candidates_from_title,
    parse_inotify_watches, parse_proc_mounts, parse_xdg_user_dirs, unix_dev_to_kdev,
};

const MAX_BFS_PER_ROOT: usize = 2500;

fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/"))
}

fn load_xdg_user_dirs(home: &Path) -> HashMap<String, PathBuf> {
    let config_home = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home.join(".config"));
    let path = config_home.join("user-dirs.dirs");
    match fs::read_to_string(path) {
        Ok(content) => parse_xdg_user_dirs(&content, home),
        Err(_) => HashMap::new(),
    }
}

fn load_user_mounts() -> Vec<PathBuf> {
    match fs::read_to_string("/proc/mounts") {
        Ok(content) => parse_proc_mounts(&content),
        Err(_) => Vec::new(),
    }
}

/// Resolves the current directory of a Linux file manager window given its metadata.
pub fn resolve_file_manager_path_from_meta(
    inst: &str,
    cls: &str,
    title: &str,
    pid: Option<u32>,
    win_id: u64,
) -> Option<PathBuf> {
    classify_file_manager(inst, cls)?;

    let home = home_dir();
    let user_dirs = load_xdg_user_dirs(&home);

    // Strategy 1: Direct / XDG / well-known title path extraction.
    for p in extract_path_candidates_from_title(title, &home, &user_dirs) {
        if p.is_dir() {
            log::info(&format!(
                "FM win=0x{win_id:x} ({inst}/{cls}) title='{title}' -> resolved via title: {}",
                p.display()
            ));
            return Some(p);
        }
    }

    let base_hint = extract_basename_hint_from_title(title);

    // Strategy 2: Inspect `/proc/<pid>/fd` & `/proc/<pid>/cwd` for matching directory handles.
    if let (Some(pid), Some(hint)) = (pid, base_hint.as_deref()) {
        if let Some(p) = probe_proc_directory(pid, hint) {
            log::info(&format!(
                "FM win=0x{win_id:x} ({inst}/{cls}) title='{title}' pid={pid} -> resolved via /proc: {}",
                p.display()
            ));
            return Some(p);
        }
    }

    // Strategy 3: Basename-only title + `(sdev, ino)` inotify watches + per-root BFS.
    let watched_pairs = pid.map(collect_inotify_watches).unwrap_or_default();
    let inotify_count = watched_pairs.len();
    let user_mounts = load_user_mounts();

    if let Some(ref hint) = base_hint {
        if let Some((p, method)) =
            find_dir_by_basename_and_watches(&home, hint, &watched_pairs, &user_mounts)
        {
            log::info(&format!(
                "FM win=0x{win_id:x} ({inst}/{cls}) title='{title}' pid={pid:?} -> resolved via {method}: {}",
                p.display()
            ));
            return Some(p);
        }
    }

    // Strategy 4: Arbitrary disk / USB volume label matching against user mount points via inotify `(sdev, ino)`.
    if !watched_pairs.is_empty() {
        let mut mount_hits = Vec::new();
        for mp in &user_mounts {
            if let Ok(meta) = fs::metadata(mp) {
                let key = (unix_dev_to_kdev(meta.dev()), meta.ino());
                if watched_pairs.contains(&key) {
                    mount_hits.push(mp.clone());
                }
            }
        }
        if mount_hits.len() == 1 {
            let p = mount_hits.into_iter().next().unwrap();
            log::info(&format!(
                "FM win=0x{win_id:x} ({inst}/{cls}) title='{title}' pid={pid:?} -> resolved via inotify+mountpoint: {}",
                p.display()
            ));
            return Some(p);
        }
    }

    log::warn(&format!(
        "FM win=0x{win_id:x} ({inst}/{cls}) title='{title}' pid={pid:?} inotify_watches={inotify_count} -> failed to resolve directory"
    ));
    None
}

/// Resolves the current directory of a specific X11 file manager window (Peony / dde-file-manager / Nautilus / etc.).
pub fn get_file_manager_path_for_window(
    conn: &RustConnection,
    atoms: &X11Atoms,
    win: Window,
) -> Option<PathBuf> {
    let (inst, cls) = get_wm_class(conn, win);
    let title = get_window_title(conn, win, atoms);
    let pid = get_window_pid(conn, win, atoms);
    resolve_file_manager_path_from_meta(&inst, &cls, &title, pid, u64::from(win))
}

/// Returns the current directory of the topmost (most recently active) Linux file manager window.
pub fn get_topmost_file_manager_path(
    conn: &RustConnection,
    root: Window,
    atoms: &X11Atoms,
) -> Option<PathBuf> {
    let stacking = get_client_list_stacking(conn, root, atoms);
    for &win in stacking.iter().rev() {
        let types = get_window_types(conn, win, atoms);
        if types.contains(&atoms.net_wm_window_type_desktop)
            || types.contains(&atoms.net_wm_window_type_dock)
        {
            continue;
        }
        let (inst, cls) = get_wm_class(conn, win);
        if classify_file_manager(&inst, &cls).is_none() {
            continue;
        }
        if let Some(path) = get_file_manager_path_for_window(conn, atoms, win) {
            return Some(path);
        }
    }
    log::warn("No topmost file manager window with a resolvable directory found.");
    None
}

fn probe_proc_directory(pid: u32, base_hint: &str) -> Option<PathBuf> {
    let fd_dir = PathBuf::from(format!("/proc/{pid}/fd"));
    let mut matching_fds = Vec::new();
    if let Ok(entries) = fs::read_dir(&fd_dir) {
        for entry in entries.flatten() {
            if let Ok(target) = fs::read_link(entry.path()) {
                if !target.is_dir() {
                    continue;
                }
                let s = target.to_string_lossy();
                if s == "/" || s.starts_with("/proc") || s.starts_with("/sys") || s.starts_with("/dev") {
                    continue;
                }
                if !base_hint.is_empty() {
                    if let Some(name) = target.file_name().and_then(|n| n.to_str()) {
                        if name == base_hint {
                            matching_fds.push(target);
                        }
                    }
                }
            }
        }
    }
    if matching_fds.len() == 1 {
        return matching_fds.into_iter().next();
    }

    let cwd_path = PathBuf::from(format!("/proc/{pid}/cwd"));
    if let Ok(cwd) = fs::read_link(cwd_path) {
        if cwd.is_dir() {
            let s = cwd.to_string_lossy();
            if s != "/" && !base_hint.is_empty() {
                if let Some(name) = cwd.file_name().and_then(|n| n.to_str()) {
                    if name == base_hint {
                        return Some(cwd);
                    }
                }
            }
        }
    }
    None
}

fn collect_inotify_watches(pid: u32) -> HashSet<(u64, u64)> {
    let mut watches = HashSet::new();
    let fdinfo_dir = PathBuf::from(format!("/proc/{pid}/fdinfo"));
    let Ok(entries) = fs::read_dir(&fdinfo_dir) else {
        return watches;
    };
    for entry in entries.flatten() {
        if let Ok(content) = fs::read_to_string(entry.path()) {
            for pair in parse_inotify_watches(&content) {
                watches.insert(pair);
            }
        }
    }
    watches
}

fn push_unique_root(
    roots: &mut Vec<(PathBuf, usize, bool)>,
    seen_roots: &mut HashSet<PathBuf>,
    path: PathBuf,
    max_depth: usize,
    is_priority: bool,
) {
    if path.is_dir() && path != Path::new("/") && seen_roots.insert(path.clone()) {
        roots.push((path, max_depth, is_priority));
    }
}

fn find_dir_by_basename_and_watches(
    home: &Path,
    base_hint: &str,
    watched_pairs: &HashSet<(u64, u64)>,
    user_mounts: &[PathBuf],
) -> Option<(PathBuf, &'static str)> {
    let include_hidden = base_hint.starts_with('.');
    let mut search_roots: Vec<(PathBuf, usize, bool)> = Vec::new();
    let mut seen_roots: HashSet<PathBuf> = HashSet::new();

    push_unique_root(&mut search_roots, &mut seen_roots, home.to_path_buf(), 5, true);
    push_unique_root(&mut search_roots, &mut seen_roots, PathBuf::from("/data"), 5, true);

    let user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_default();
    if !user.is_empty() {
        for base in ["/media", "/run/media"] {
            push_unique_root(
                &mut search_roots,
                &mut seen_roots,
                PathBuf::from(base).join(&user),
                3,
                false,
            );
        }
    }
    for fixed in ["/mnt", "/tmp", "/opt"] {
        push_unique_root(&mut search_roots, &mut seen_roots, PathBuf::from(fixed), 3, false);
    }
    for mp in user_mounts {
        push_unique_root(&mut search_roots, &mut seen_roots, mp.clone(), 3, false);
    }

    let mut priority_matches: Vec<PathBuf> = Vec::new();
    let mut other_matches: Vec<PathBuf> = Vec::new();

    if !base_hint.contains('/') && base_hint != "." && base_hint != ".." {
        let top_level = Path::new("/").join(base_hint);
        if top_level.is_dir() {
            if !watched_pairs.is_empty() {
                if let Ok(meta) = fs::metadata(&top_level) {
                    let key = (unix_dev_to_kdev(meta.dev()), meta.ino());
                    if watched_pairs.contains(&key) {
                        return Some((top_level, "inotify(sdev,ino)+top-level"));
                    }
                }
            }
            if !other_matches.contains(&top_level) {
                other_matches.push(top_level);
            }
        }
    }

    for (root, max_depth, is_priority) in search_roots {
        let mut queue: VecDeque<(PathBuf, usize)> = VecDeque::new();
        let mut seen_paths: HashSet<PathBuf> = HashSet::new();
        seen_paths.insert(root.clone());
        queue.push_back((root, max_depth));

        let mut visited = 0usize;
        while let Some((dir, remaining_depth)) = queue.pop_front() {
            if visited >= MAX_BFS_PER_ROOT {
                break;
            }
            visited += 1;

            if dir.file_name().and_then(|n| n.to_str()) == Some(base_hint) {
                if !watched_pairs.is_empty() {
                    if let Ok(meta) = fs::metadata(&dir) {
                        let key = (unix_dev_to_kdev(meta.dev()), meta.ino());
                        if watched_pairs.contains(&key) {
                            return Some((dir, "inotify(sdev,ino)+basename"));
                        }
                    }
                }
                if is_priority {
                    if !priority_matches.contains(&dir) {
                        priority_matches.push(dir.clone());
                    }
                } else if !other_matches.contains(&dir) {
                    other_matches.push(dir.clone());
                }
            }

            if remaining_depth == 0 {
                continue;
            }

            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let Ok(ft) = entry.file_type() else {
                    continue;
                };
                if ft.is_symlink() || !ft.is_dir() {
                    continue;
                }
                let name_os = entry.file_name();
                let Some(name) = name_os.to_str() else {
                    continue;
                };
                if !include_hidden && name.starts_with('.') {
                    continue;
                }
                if (name == "node_modules" || name == "__pycache__") && base_hint != name {
                    continue;
                }
                let child = entry.path();
                if seen_paths.insert(child.clone()) {
                    queue.push_back((child, remaining_depth - 1));
                }
            }
        }
    }

    if priority_matches.len() == 1 {
        return Some((
            priority_matches.into_iter().next().unwrap(),
            "unique user-root basename",
        ));
    }
    if priority_matches.len() > 1 {
        let preview: Vec<String> = priority_matches
            .iter()
            .take(5)
            .map(|p| p.display().to_string())
            .collect();
        log::debug(&format!(
            "Multiple user-root basename matches for '{base_hint}' ({}), picking first: {:?}",
            priority_matches.len(),
            preview
        ));
        return Some((
            priority_matches.into_iter().next().unwrap(),
            "shallowest user-root basename",
        ));
    }
    if other_matches.len() == 1 {
        return Some((
            other_matches.into_iter().next().unwrap(),
            "unique mount/root basename",
        ));
    }
    None
}
