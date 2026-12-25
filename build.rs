// 把清单（DPI 感知 + comctl32 v6 + asInvoker）链进 exe。
// MSVC 链接器支持 /MANIFESTINPUT，和 Rust 自带的那份清单合并。
use std::path::Path;

fn main() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("app.manifest");
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    println!("cargo:rustc-link-arg=/MANIFESTUAC:level='asInvoker' uiAccess='false'");
    println!("cargo:rerun-if-changed=app.manifest");
}
