use std::fs;
use std::path::{Path, PathBuf};

use crate::i18n::{self, fmt1, Lang};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
use std::process::Command;

#[cfg(windows)]
const TASK_NAME: &str = "FolderHop";
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Returns true if FolderHop autostart is currently enabled.
pub fn is_autostart_enabled() -> bool {
    #[cfg(windows)]
    {
        let output = Command::new("schtasks.exe")
            .args(["/Query", "/TN", TASK_NAME])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        matches!(output, Ok(o) if o.status.success())
    }
    #[cfg(not(windows))]
    {
        linux_desktop_entry_path().exists()
    }
}

/// Enables or disables logon autostart (Task Scheduler on Windows, XDG `.desktop` on Linux).
pub fn set_autostart(enabled: bool, lang: Lang) -> Result<(), String> {
    let strs = i18n::strings(lang);

    #[cfg(windows)]
    {
        if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| fmt1(&strs.err_autostart_exe_path, "{err}", &e.to_string()))?;
            let xml = build_task_xml(&exe);

            let tmp_path =
                std::env::temp_dir().join(format!("folderhop_task_{}.xml", std::process::id()));
            fs::write(&tmp_path, encode_utf16le_with_bom(&xml))
                .map_err(|e| fmt1(&strs.err_autostart_write_xml, "{err}", &e.to_string()))?;

            let tmp_str = tmp_path.to_string_lossy().into_owned();
            let output = Command::new("schtasks.exe")
                .args(["/Create", "/TN", TASK_NAME, "/XML", &tmp_str, "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();

            let _ = fs::remove_file(&tmp_path);

            match output {
                Ok(o) if o.status.success() => Ok(()),
                Ok(o) => {
                    let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
                    let out = String::from_utf8_lossy(&o.stdout).trim().to_string();
                    let detail = if err.is_empty() { out } else { err };
                    Err(fmt1(&strs.err_autostart_create_task, "{detail}", &detail))
                }
                Err(e) => Err(fmt1(
                    &strs.err_autostart_spawn_schtasks,
                    "{err}",
                    &e.to_string(),
                )),
            }
        } else {
            let output = Command::new("schtasks.exe")
                .args(["/Delete", "/TN", TASK_NAME, "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();

            match output {
                Ok(o) if o.status.success() => Ok(()),
                Ok(o) => {
                    if !is_autostart_enabled() {
                        return Ok(());
                    }
                    let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
                    let out = String::from_utf8_lossy(&o.stdout).trim().to_string();
                    let detail = if err.is_empty() { out } else { err };
                    Err(fmt1(&strs.err_autostart_delete_task, "{detail}", &detail))
                }
                Err(e) => Err(fmt1(
                    &strs.err_autostart_spawn_schtasks,
                    "{err}",
                    &e.to_string(),
                )),
            }
        }
    }

    #[cfg(not(windows))]
    {
        let path = linux_desktop_entry_path();
        if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| fmt1(&strs.err_autostart_exe_path, "{err}", &e.to_string()))?;
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| fmt1(&strs.err_config_create_dir, "{err}", &e.to_string()))?;
            }
            let content = build_linux_desktop_entry(&exe);
            fs::write(&path, content)
                .map_err(|e| fmt1(&strs.err_config_write, "{err}", &e.to_string()))
        } else if path.exists() {
            fs::remove_file(&path)
                .map_err(|e| fmt1(&strs.err_config_write, "{err}", &e.to_string()))
        } else {
            Ok(())
        }
    }
}

#[allow(dead_code)]
fn linux_desktop_entry_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        let trimmed = xdg.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed)
                .join("autostart")
                .join("folderhop.desktop");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let trimmed = home.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed)
                .join(".config")
                .join("autostart")
                .join("folderhop.desktop");
        }
    }
    PathBuf::from("folderhop.desktop")
}

/// Builds an XDG autostart `.desktop` entry for Linux (Kylin UKUI / UOS DDE / GNOME / KDE).
pub fn build_linux_desktop_entry(exe_path: &Path) -> String {
    let exe_str = exe_path.to_string_lossy();
    let escaped = exe_str.replace('\\', "\\\\").replace('"', "\\\"");
    let exec_field = if exe_str.contains(' ') {
        format!("\"{escaped}\"")
    } else {
        escaped
    };
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=FolderHop\n\
         Comment=Quick path jump for file dialogs and terminals\n\
         Exec={exec_field}\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n\
         X-DDE-Autostart-enabled=true\n"
    )
}

/// Builds a Task Scheduler v1.2 XML definition for elevated logon startup.
pub fn build_task_xml(exe_path: &Path) -> String {
    let exe_str = escape_xml(&exe_path.to_string_lossy());
    let work_dir = exe_path
        .parent()
        .map(|p| escape_xml(&p.to_string_lossy()))
        .unwrap_or_default();

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n\
         <Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\r\n\
           <Triggers>\r\n\
             <LogonTrigger>\r\n\
               <Enabled>true</Enabled>\r\n\
             </LogonTrigger>\r\n\
           </Triggers>\r\n\
           <Principals>\r\n\
             <Principal id=\"Author\">\r\n\
               <LogonType>InteractiveToken</LogonType>\r\n\
               <RunLevel>HighestAvailable</RunLevel>\r\n\
             </Principal>\r\n\
           </Principals>\r\n\
           <Settings>\r\n\
             <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\r\n\
             <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\r\n\
             <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\r\n\
             <AllowHardTerminate>true</AllowHardTerminate>\r\n\
             <StartWhenAvailable>true</StartWhenAvailable>\r\n\
             <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>\r\n\
             <AllowStartOnDemand>true</AllowStartOnDemand>\r\n\
             <Enabled>true</Enabled>\r\n\
             <Hidden>false</Hidden>\r\n\
             <RunOnlyIfIdle>false</RunOnlyIfIdle>\r\n\
             <WakeToRun>false</WakeToRun>\r\n\
             <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\r\n\
             <Priority>7</Priority>\r\n\
           </Settings>\r\n\
           <Actions Context=\"Author\">\r\n\
             <Exec>\r\n\
               <Command>{exe_str}</Command>\r\n\
               <WorkingDirectory>{work_dir}</WorkingDirectory>\r\n\
             </Exec>\r\n\
           </Actions>\r\n\
         </Task>\r\n"
    )
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(any(windows, test))]
#[allow(dead_code)]
fn encode_utf16le_with_bom(s: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(2 + s.len() * 2);
    bytes.push(0xFF);
    bytes.push(0xFE);
    for unit in s.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn task_xml_contains_required_elements_and_escapes() {
        let xml = build_task_xml(Path::new(r"D:\Tools\A&B\folderhop.exe"));
        assert!(xml.contains("<LogonTrigger>"));
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(xml.contains("<Command>D:\\Tools\\A&amp;B\\folderhop.exe</Command>"));
        assert!(xml.contains("<WorkingDirectory>D:\\Tools\\A&amp;B</WorkingDirectory>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
    }

    #[test]
    fn linux_desktop_entry_formats_exec_properly() {
        let simple = build_linux_desktop_entry(Path::new("/usr/local/bin/folderhop"));
        assert!(simple.contains("Exec=/usr/local/bin/folderhop\n"));
        assert!(simple.contains("Type=Application\n"));
        assert!(simple.contains("X-DDE-Autostart-enabled=true\n"));

        let spaced = build_linux_desktop_entry(Path::new("/opt/My Apps/folderhop"));
        assert!(spaced.contains("Exec=\"/opt/My Apps/folderhop\"\n"));
    }
}
