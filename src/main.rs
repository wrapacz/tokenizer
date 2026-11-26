use std::env;

fn main() {
    let usage_message = "usage: tokenizer <path>";
    let dir = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("{}", usage_message);
        std::process::exit(1);
    });
}
