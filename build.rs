// 把清单（DPI 感知 + comctl32 v6 + asInvoker）与应用程序图标链进 exe。
// 资源不依赖 rc.exe：build/icon_obj.rs 读取 assets/app.ico 与 app.manifest，
// 生成含 .rsrc$01/.rsrc$02 资源段与 RT_MANIFEST 的 COFF 目标文件（等价 cvtres 产物），
// 再用 /MANIFEST:NO 关闭链接器自动生成的清单资源，避免重复资源文件。
// 仅 Windows 目标需要；macOS/Linux 跳过链接参数，仅保留 rerun 追踪。
#[path = "build/coff.rs"]
mod coff;
#[path = "build/icon_obj.rs"]
mod icon_obj;
#[path = "build/version_info.rs"]
mod version_info;

use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/coff.rs");
    println!("cargo:rerun-if-changed=build/icon_obj.rs");
    println!("cargo:rerun-if-changed=build/version_info.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest_path = root.join("app.manifest");
    println!("cargo:rerun-if-changed=app.manifest");
    let manifest = fs::read(&manifest_path).unwrap_or_else(|e| panic!("读取清单失败: {e}"));
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let obj = icon_obj::generate(&root.join("assets/app.ico"), &manifest, &version);
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("app_resources.obj");
    fs::write(&out, obj).unwrap_or_else(|e| panic!("写入资源对象失败: {e}"));
    println!("cargo:rustc-link-arg=/MANIFEST:NO");
    println!("cargo:rustc-link-arg={}", out.display());
}
