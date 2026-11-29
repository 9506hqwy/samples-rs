use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dst_path = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &dst_path)?;
        } else {
            fs::copy(entry.path(), dst_path)?;
        }
    }
    Ok(())
}

fn main() {
    let src_dir = Path::new("src");
    let public_dir = src_dir.join("public");
    // ディレクトリ配下のファイルに変更があった場合に実行する。
    println!("cargo:rerun-if-changed={}", public_dir.display());

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let profile = out_dir.ancestors().nth(4).unwrap();
    let dest_dir = profile.join("public");

    copy_dir_all(&public_dir, &dest_dir).unwrap();
}
