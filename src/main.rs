use std::{
    env,
    fs::File,
    path::{Path, PathBuf},
};

use memmap2::Mmap;

fn main() {
    let usage_message = "usage: tokenizer <path>";
    let dir = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("{}", usage_message);
        std::process::exit(1);
    });
    let txt_files = list_txt_files(Path::new(&dir)).unwrap_or_else(|err| {
        eprintln!("cannot read {dir}: {err}");
        std::process::exit(1);
    });
    for file in &txt_files {
        match map_file(file) {
            Ok(Some(mem_map)) => {
                let word_list = words(&mem_map);
                eprintln!("file: {}, word count: {}", file.display(), word_list.len())
            }
            Ok(None) => {} // empty file
            Err(err) => {
                eprintln!("cannot map {}: {err}", file.display())
            }
        }
    }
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

fn map_file(path: &Path) -> std::io::Result<Option<Mmap>> {
    let file = File::open(path)?;
    let len = file.metadata()?.len();
    if len == 0 {
        return Ok(None);
    }
    // SAFETY: we assume that no other process modifies or truncates the file while it's mapped
    let mmap = unsafe { Mmap::map(&file)? };
    Ok(Some(mmap))
}

fn words(data: &[u8]) -> Vec<&[u8]> {
    let mut start: Option<usize> = None;
    let mut words: Vec<&[u8]> = Vec::new();
    for (index, &input_byte) in data.iter().enumerate() {
        match (start, is_word(input_byte)) {
            (None, true) => start = Some(index),
            (Some(s), false) => {
                words.push(&data[s..index]);
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        words.push(&data[s..])
    }
    words
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'\'' || b >= 0x80
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_has_no_words() {
        assert!(words(b"").is_empty());
    }

    #[test]
    fn single_word() {
        assert_eq!(words(b"test"), vec![b"test".as_slice()]);
    }

    #[test]
    fn splits_on_spaces() {
        assert_eq!(
            words(b"hello world"),
            vec![b"hello".as_slice(), b"world".as_slice()]
        );
    }

    #[test]
    fn ignores_leading_and_trailing_separators() {
        assert_eq!(words(b"  a  b  "), vec![b"a".as_slice(), b"b".as_slice()]);
    }

    #[test]
    fn splits_on_punctuation() {
        assert_eq!(
            words(b"a,b;c"),
            vec![b"a".as_slice(), b"b".as_slice(), b"c".as_slice()]
        );
    }

    #[test]
    fn word_at_end_of_input_is_kept() {
        assert_eq!(
            words(b"x   is trailing"),
            vec![b"x".as_slice(), b"is".as_slice(), b"trailing".as_slice()]
        );
    }
}
