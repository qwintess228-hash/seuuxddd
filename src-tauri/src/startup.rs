use std::io::Write;
use std::path::PathBuf;

pub fn log_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let path = dir.join("startup_error.log");
            if std::fs::OpenOptions::new().create(true).append(true).open(&path).is_ok() {
                return path;
            }
        }
    }
    let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("seuuxd launcher");
    let _ = std::fs::create_dir_all(&base);
    base.join("startup_error.log")
}

pub fn log(message: &str) {
    let path = log_path();
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "[{}] {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), message);
    }
}

#[cfg(windows)]
fn message_box(text: &str) {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: *mut c_void, text: *const u16, caption: *const u16, utype: u32) -> i32;
    }
    let body: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let title: Vec<u16> = "seuuxd launcher".encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { MessageBoxW(std::ptr::null_mut(), body.as_ptr(), title.as_ptr(), 0x10); }
}

#[cfg(not(windows))]
fn message_box(text: &str) { eprintln!("{}", text); }

pub fn fatal(message: &str) {
    log(&format!("FATAL: {}", message));
    message_box(&format!(
        "Не удалось запустить seuuxd launcher.\n\n{}\n\nПодробности записаны в startup_error.log рядом с .exe.",
        message
    ));
}

pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        fatal(&format!("PANIC at {}: {}", location, info));
        default_hook(info);
    }));
}
