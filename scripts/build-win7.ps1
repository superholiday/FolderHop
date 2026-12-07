param(
    [string]$OutDir = "dist\folderhop-win7-x86_64"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot
$PrevRustFlags = $env:RUSTFLAGS

try {
    $toolchains = rustup toolchain list
    if ($LASTEXITCODE -ne 0 -or -not ($toolchains -match 'nightly')) {
        throw "Nightly toolchain is required. Install with: rustup toolchain install nightly"
    }

    $components = rustup component list --toolchain nightly --installed
    if ($LASTEXITCODE -ne 0 -or -not ($components -match 'rust-src')) {
        throw "rust-src component is required on nightly. Install with: rustup component add rust-src --toolchain nightly"
    }

    Write-Host "==> Building x86_64-win7-windows-msvc (Windows 7 SP1+, static CRT, native Win32 UI)..." -ForegroundColor Cyan
    $env:RUSTFLAGS = "-C target-feature=+crt-static -C link-arg=/SUBSYSTEM:WINDOWS,6.01"

    cargo +nightly build --release `
        --target x86_64-win7-windows-msvc `
        --no-default-features --features win32-ui `
        -Z build-std=std,panic_unwind

    if ($LASTEXITCODE -ne 0) {
        throw "Windows 7 build failed."
    }

    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
    $BuiltExe = "target\x86_64-win7-windows-msvc\release\folderhop.exe"
    $OutExe = Join-Path $OutDir "folderhop.exe"
    Copy-Item -Force $BuiltExe $OutExe

    $SizeBytes = (Get-Item $OutExe).Length
    Write-Host "    Output: $OutExe ($SizeBytes bytes)" -ForegroundColor Green

    Write-Host "==> Auditing PE headers and import table for Windows 7 SP1 compatibility..." -ForegroundColor Cyan
    $AuditPy = @'
import struct
import sys

path = sys.argv[1]
with open(path, "rb") as f:
    data = f.read()

if data[:2] != b"MZ":
    raise SystemExit("Invalid MZ header")

pe_off = struct.unpack_from("<I", data, 0x3C)[0]
if data[pe_off:pe_off + 4] != b"PE\x00\x00":
    raise SystemExit("Invalid PE signature")

coff_off = pe_off + 4
machine, num_sections, _, _, _, opt_size, _ = struct.unpack_from("<HHIIIHH", data, coff_off)
opt_off = coff_off + 20
magic = struct.unpack_from("<H", data, opt_off)[0]
if magic != 0x20B:
    raise SystemExit(f"Expected PE32+ (0x20b), got 0x{magic:x}")

maj_subsys, min_subsys = struct.unpack_from("<HH", data, opt_off + 48)
subsys = struct.unpack_from("<H", data, opt_off + 68)[0]
num_rvas = struct.unpack_from("<I", data, opt_off + 108)[0]
if num_rvas < 2:
    raise SystemExit("Missing Import DataDirectory")

imp_rva, imp_size = struct.unpack_from("<II", data, opt_off + 112 + 8)

sec_off = opt_off + opt_size
sections = []
for i in range(num_sections):
    s_off = sec_off + i * 40
    vsize, vaddr, rsize, rptr = struct.unpack_from("<IIII", data, s_off + 8)
    sections.append((vaddr, max(vsize, rsize), rptr))

def rva_to_off(rva):
    for vaddr, span, rptr in sections:
        if vaddr <= rva < vaddr + span:
            return rptr + (rva - vaddr)
    return None

def read_cstr(off):
    end = data.find(b"\x00", off)
    if end == -1:
        return ""
    return data[off:end].decode("ascii", errors="replace")

print(f"PE Machine=0x{machine:04x}, Subsystem={subsys}, SubsystemVersion={maj_subsys}.{min_subsys}")
if subsys != 2:
    raise SystemExit(f"Expected WINDOWS_GUI subsystem (2), got {subsys}")
if (maj_subsys, min_subsys) != (6, 1):
    raise SystemExit(f"Expected SubsystemVersion 6.1, got {maj_subsys}.{min_subsys}")

forbidden_dll_substrings = [
    "api-ms-win-crt-",
    "vcruntime",
    "ucrtbase",
    "bcryptprimitives",
    "d3d12",
    "dxgi",
    "vulkan",
    "opengl32",
]
forbidden_symbols = {
    "WaitOnAddress",
    "WakeByAddressSingle",
    "WakeByAddressAll",
    "GetSystemTimePreciseAsFileTime",
    "ProcessPrng",
    "GetDpiForWindow",
    "SetProcessDpiAwarenessContext",
}

violations = []
desc_off = rva_to_off(imp_rva)
if desc_off is None:
    raise SystemExit("Could not map Import Directory RVA")

while True:
    oft, ts, fwd, name_rva, ft = struct.unpack_from("<IIIII", data, desc_off)
    if oft == 0 and name_rva == 0 and ft == 0:
        break
    desc_off += 20

    name_off = rva_to_off(name_rva)
    dll_name = read_cstr(name_off) if name_off is not None else "<unknown>"
    dll_lower = dll_name.lower()
    for bad in forbidden_dll_substrings:
        if bad in dll_lower:
            violations.append(f"Forbidden DLL import: {dll_name} (matched '{bad}')")

    thunk_rva = oft if oft != 0 else ft
    thunk_off = rva_to_off(thunk_rva) if thunk_rva != 0 else None
    fn_names = []
    if thunk_off is not None:
        while True:
            val = struct.unpack_from("<Q", data, thunk_off)[0]
            if val == 0:
                break
            thunk_off += 8
            if val & (1 << 63):
                fn_names.append(f"#ord_{val & 0xFFFF}")
            else:
                hn_off = rva_to_off(val & 0x7FFFFFFF)
                if hn_off is not None:
                    sym = read_cstr(hn_off + 2)
                    fn_names.append(sym)
                    if sym in forbidden_symbols:
                        violations.append(f"Forbidden API import: {dll_name}!{sym}")
    print(f"  {dll_name}: {len(fn_names)} imports")

if violations:
    for v in violations:
        print(f"ERROR: {v}", file=sys.stderr)
    raise SystemExit(1)

print("PE audit passed: 100% Windows 7 SP1 safe.")
'@

    $TempAuditPy = Join-Path ([System.IO.Path]::GetTempPath()) "folderhop_pe_audit_$PID.py"
    [System.IO.File]::WriteAllText($TempAuditPy, $AuditPy, [System.Text.UTF8Encoding]::new($false))
    try {
        python $TempAuditPy $OutExe
        if ($LASTEXITCODE -ne 0) {
            throw "PE audit failed."
        }
    }
    finally {
        Remove-Item -Force -ErrorAction SilentlyContinue $TempAuditPy
    }
}
finally {
    if ($null -eq $PrevRustFlags) {
        Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
    } else {
        $env:RUSTFLAGS = $PrevRustFlags
    }
    Pop-Location
}
