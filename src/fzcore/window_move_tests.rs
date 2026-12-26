use super::*;

#[test]
fn forget_window_clears_restore_and_transparency_entries() {
    let raw = 0x7ffe_1234_isize;
    let hwnd = HWND(raw as *mut _);
    save_window_size(hwnd);
    assert!(has_saved_size(hwnd));
    set_drag_transparency(hwnd, true);
    {
        let map = transparency_map().lock().unwrap_or_else(|e| e.into_inner());
        assert!(map.contains_key(&raw));
    }
    forget_window(raw);
    assert!(!has_saved_size(hwnd));
    let map = transparency_map().lock().unwrap_or_else(|e| e.into_inner());
    assert!(!map.contains_key(&raw));
}
