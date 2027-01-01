//! 窗口类归属校验：同名类的冒充进程必须被拒绝，查不到映像时按自身处理。

use super::image_accepted;
use std::path::Path;

#[test]
fn impostor_image_is_rejected() {
    let own = Path::new(r"C:\app\rust-fancyzones.exe");
    assert!(image_accepted(Some(own), Some(own)));
    // Windows 路径大小写不敏感
    assert!(image_accepted(
        Some(Path::new(r"c:\APP\rust-fancyzones.exe")),
        Some(own)
    ));
    assert!(!image_accepted(
        Some(Path::new(r"C:\other\fake.exe")),
        Some(own)
    ));
    // 查不到映像 / 查不到自身路径：不做判定，保持原行为
    assert!(image_accepted(None, Some(own)));
    assert!(image_accepted(Some(Path::new(r"C:\other\fake.exe")), None));
}
