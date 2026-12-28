fn main() {
 let square = std::env::var_os("CARGO_FEATURE_PANEL_SQUARE").is_some();
 let landscape = std::env::var_os("CARGO_FEATURE_PANEL_4X3").is_some();
 let edition = match (square, landscape) {
     (true, false) => "-square",
     (false, true) => "-4x3",
     (false, false) => "",
     (true, true) => panic!("select one panel edition per build"),
 };
 let windows_host = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
     && std::env::var_os("CARGO_FEATURE_HOST").is_some();
 let revision = if windows_host { "r31-pc2" } else { "r31" };
 println!("cargo:rustc-env=SLOT_VERSION=1.9.0-zh-CN-{revision}{edition}");
 println!("cargo:rustc-env=SLOT_GIT_HASH=R31V90S");
 println!("cargo:rustc-env=SLOT_GIT_DIRTY=1");
 println!("cargo:rustc-env=SLOT_BUILD_DATE=2026-12-11");
}
