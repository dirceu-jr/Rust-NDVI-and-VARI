use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");

    if let Ok(output) = Command::new("pkg-config")
        .args(["--libs-only-L", "vips"])
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for flag in stdout.split_whitespace() {
                if let Some(path) = flag.strip_prefix("-L") {
                    println!("cargo:rustc-link-search=native={path}");
                }
            }
            return;
        }
    }

    for fallback in ["/opt/homebrew/lib", "/usr/local/lib"] {
        if std::path::Path::new(fallback).is_dir() {
            println!("cargo:rustc-link-search=native={fallback}");
        }
    }
}
