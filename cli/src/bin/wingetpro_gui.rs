#![windows_subsystem = "windows"]

use std::env;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::ptr::null_mut;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MB_OK_ICONERROR: u32 = 0x0000_0010;

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: *mut core::ffi::c_void, text: *const u16, caption: *const u16, utype: u32) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn show_error(msg: &str) {
    let text = to_wide(msg);
    let title = to_wide("WinGetPro GUI Launcher");
    unsafe {
        MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_OK_ICONERROR);
    }
}

fn resolve_pythonw(exe_dir: &Path) -> PathBuf {
    let venv_pyw = exe_dir.join(".venv").join("Scripts").join("pythonw.exe");
    if venv_pyw.is_file() {
        return venv_pyw;
    }
    PathBuf::from("pythonw.exe")
}

fn launch(exe_dir: &Path) -> Result<(), String> {
    let script = exe_dir.join("launch_gui.py");
    if !script.is_file() {
        return Err(format!(
            "Could not find Flask GUI script next to launcher.\nExpected: {}",
            script.display()
        ));
    }
    let pythonw = resolve_pythonw(exe_dir);
    Command::new(&pythonw)
        .arg(&script)
        .current_dir(exe_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed to start WinGetPro GUI ({}): {e}", pythonw.display()))?;
    Ok(())
}

fn main() -> ExitCode {
    let exe_dir = match env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) {
        Some(dir) => dir,
        None => {
            show_error("Failed to determine launcher directory.");
            return ExitCode::FAILURE;
        }
    };
    if let Err(err) = launch(&exe_dir) {
        show_error(&err);
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
