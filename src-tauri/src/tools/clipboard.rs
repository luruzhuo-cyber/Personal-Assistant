#[cfg(windows)]
pub fn copy(owner: usize, text: &str, clear_after: bool) -> Result<(), String> {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(owner: *mut c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(format: u32, data: *mut c_void) -> *mut c_void;
        fn GetClipboardSequenceNumber() -> u32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
        fn GlobalLock(handle: *mut c_void) -> *mut c_void;
        fn GlobalUnlock(handle: *mut c_void) -> i32;
        fn GlobalFree(handle: *mut c_void) -> *mut c_void;
    }
    let data: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    if text.contains('\0') {
        return Err("复制内容包含无效字符".into());
    }
    let sequence = unsafe {
        let mem = GlobalAlloc(2, data.len() * 2);
        if mem.is_null() {
            return Err("剪贴板内存不足".into());
        }
        let ptr = GlobalLock(mem);
        if ptr.is_null() {
            GlobalFree(mem);
            return Err("无法访问剪贴板内存".into());
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), ptr.cast(), data.len());
        GlobalUnlock(mem);
        if OpenClipboard(owner as *mut c_void) == 0 {
            GlobalFree(mem);
            return Err("剪贴板正在使用，请重试".into());
        }
        if EmptyClipboard() == 0 || SetClipboardData(13, mem).is_null() {
            CloseClipboard();
            GlobalFree(mem);
            return Err("复制失败，请重试".into());
        }
        let sequence = GetClipboardSequenceNumber();
        CloseClipboard();
        sequence
    };
    if clear_after {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(30));
            unsafe {
                if GetClipboardSequenceNumber() == sequence
                    && OpenClipboard(owner as *mut c_void) != 0
                {
                    if GetClipboardSequenceNumber() == sequence {
                        EmptyClipboard();
                    }
                    CloseClipboard();
                }
            }
        });
    }
    Ok(())
}
#[cfg(not(windows))]
pub fn copy(_owner: usize, _text: &str, _clear_after: bool) -> Result<(), String> {
    Err("剪贴板适配为Windows".into())
}
