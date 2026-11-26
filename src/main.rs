use std::{env, path::PathBuf};

fn main() {
    let usage_message = "usage: tokenizer <path>";
    let dir = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("{}", usage_message);
        std::process::exit(1);
    });
    let entries = match std::fs::read_dir(&dir) {
        Ok(entr) => entr,
        Err(err) => {
            eprintln!("cannot read: {dir}: {err}");
            std::process::exit(1);
        }
    };
    let txt_files: Vec<PathBuf> = entries
        .filter_map(|entry| match entry {
            Ok(e) => Some(e.path()),
            Err(err) => {
                eprintln!("skipping entry: {err}");
                None
            }
        })
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
        })
        .collect();
}
