mod scanner;

use std::{env, fs, io, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("{args:?}");

    match args.len() {
        1 => run_prompt(),
        2 => run_file(&args[1]),
        _ => {
            println!("Usage: rlox [script]");
            process::exit(1);
        }
    }
}

/// Maintains state. Passes newline-separated stdin input to
fn run_prompt() {
    loop {
        print!("> ");
        let mut line_of_code = String::new();
        io::stdin()
            .read_line(&mut line_of_code)
            .unwrap_or_else(|_| process::exit(0));
        run(&line_of_code)
    }
}

fn run_file(file_path: &str) {
    let file_contents = fs::read_to_string(file_path).expect("invalid filepath");
    run(&file_contents);
}

fn run(source_code: &str) {
    // let tokens = Scanner::new(source_code).scan_tokens();
    // for token in tokens {
    //     println!("{token}");
    // }
}
