//! `f2j`: converts Traditional Chinese to Simplified Chinese.
//!
//! ```text
//! f2j file1.txt file2.txt   # files -> stdout
//! echo "計劃" | f2j         # stdin -> stdout
//! ```

use std::io::{self, Read, Write};
use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("usage: f2j [FILE...]   (stdin if no file)");
        return;
    }

    let mut input = String::new();
    if args.is_empty() {
        if let Err(e) = io::stdin().read_to_string(&mut input) {
            eprintln!("f2j: stdin: {e}");
            process::exit(1);
        }
    } else {
        for path in &args {
            match fs::read_to_string(path) {
                Ok(t) => input.push_str(&t),
                Err(e) => {
                    eprintln!("f2j: {path}: {e}");
                    process::exit(1);
                }
            }
        }
    }

    let out = fan2jian::convert(&input);
    if io::stdout().lock().write_all(out.as_bytes()).is_err() {
        process::exit(1);
    }
}
