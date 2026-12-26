/// 启用 Per-Monitor V2 DPI 感知，确保 `GetCursorPos` 与 `SendInput` 坐标在多屏高分缩放下保持物理像素一致。
pub fn enable_per_monitor_dpi_awareness() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
        };
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}
