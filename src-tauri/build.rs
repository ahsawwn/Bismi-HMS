use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// Top-level `dist/` folders that hold release files (APKs, installers), not
/// the web app. Embedding them would add ~200 MB, including the exe itself.
const SKIP: &[&str] = &["android", "desktop"];

fn copy_tree(from: &Path, to: &Path, top: bool) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if top && SKIP.iter().any(|skip| name == *skip) {
            continue;
        }
        let target = to.join(&name);
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target, false)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Stages the built SPA into `$OUT_DIR/spa` for `include_dir!`
/// (`server/spa.rs`). Without a `pnpm build` the folder is empty and the LAN
/// server answers 503 instead of failing the compile.
fn stage_spa() -> io::Result<()> {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let dist = manifest.join("../dist");
    let staged = PathBuf::from(env::var("OUT_DIR").unwrap()).join("spa");
    println!("cargo:rerun-if-changed={}", dist.display());
    if staged.exists() {
        fs::remove_dir_all(&staged)?;
    }
    fs::create_dir_all(&staged)?;
    if dist.join("index.html").is_file() {
        copy_tree(&dist, &staged, true)?;
    } else {
        println!("cargo:warning=dist/index.html missing: run `pnpm build`; the LAN server will not serve the web app");
    }
    Ok(())
}

fn main() {
    stage_spa().expect("staging dist/ for the LAN server");
    tauri_build::build()
}
