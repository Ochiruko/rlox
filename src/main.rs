mod expr;
mod stmt;
mod config;
mod interpreter;
mod tokens;
use config::Config;
use interpreter::Interpreter;
use std::{
    env, fs,
    io::{self, stdin, Write},
    process,
};

fn main() -> Result<(), ()> {
    let args: Vec<String> = env::args().collect();
    println!("{args:?}");

    let cfg = Config::default();

    // This block will typically return only in the case of run_file.
    match args.len() {
        1 => run_prompt(&cfg),
        2 => run_file(&cfg, &args[1]),
        _ => {
            println!("Usage: rlox [script]");
            process::exit(1);
        }
    }
    .ok_or(())
}

/// Maintains state. Passes newline-separated stdin input to run.
fn run_prompt(cfg: &Config) -> Option<()> {
    // There are no break statements, so the loop has the bottom type.
    // let mut interpreter_state = InterpreterState::new();
    loop {
        // prompt
        print!("> ");
        io::stdout()
            .flush()
            .expect("Broken stdout pipe; couldn't flush.");

        // if the line is empty (no newline, so C-c or equivalent) or an interrupt was received.
        let mut line_of_code = String::new();
        let read_result = stdin().read_line(&mut line_of_code);

        if read_result.map_or(false, |n| n == 0) {
            println!("read failure");
            return None;
        }

        if let Some(_new_state) = run(cfg, &line_of_code) {
            // interpreter_state = new_state;
        } else {
            println!("run failure");
        }
    }
}

fn run_file(cfg: &Config, file_path: &str) -> Option<()> {
    let file_contents = fs::read_to_string(file_path).expect("invalid filepath");
    return run(cfg, &file_contents);
}

fn run(cfg: &Config, source_code: &str) -> Option<()> {
    let (tokens, had_error) = tokens::scan_tokens(cfg, source_code);
    let stmts = stmt::parse(&mut tokens.iter().peekable())?;
    if had_error {
        return None;
    }
    let mut interpreter = Interpreter::new();
    for stmt in stmts {
        stmt.exec(&mut interpreter)
            .or_else(|e| Err(println!("{e}")))
            .ok()?;
    }
    return Some(());
}
