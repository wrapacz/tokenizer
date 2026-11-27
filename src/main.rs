use std::{
    env,
    path::{Path, PathBuf},
};

fn main() {
    let usage_message = "usage: tokenizer <path>";
    let dir = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("{}", usage_message);
        std::process::exit(1);
    });
    let _txt_files = list_txt_files(Path::new(&dir)).unwrap_or_else(|err| {
        eprintln!("cannot read {dir}: {err}");
        std::process::exit(1);
    });
}

fn list_txt_files(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = std::fs::read_dir(dir)?;
    let files = entries
        .filter_map(|entry| match entry {
            Ok(e) => Some(e.path()),
            Err(err) => {
                eprintln!("skipping entry: {err}");
                None
            }
        })
        .filter(|path| path.is_file() && is_txt(path))
        .collect();
    Ok(files)
}

fn is_txt(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
}
