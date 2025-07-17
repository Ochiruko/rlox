mod ast;
mod context;
mod tokens;
use context::Context;
use std::{
    env, fs,
    io::{self, Write, stdin},
    process,
};

fn main() -> Result<(), ()> {
    let args: Vec<String> = env::args().collect();
    println!("{args:?}");

    let ctx = Context::default();

    // This block will typically return only in the case of run_file.
    match args.len() {
        1 => run_prompt(&ctx),
        2 => run_file(&ctx, &args[1]),
        _ => {
            println!("Usage: rlox [script]");
            process::exit(1);
        }
    }
    .ok_or(())
}

/// Maintains state. Passes newline-separated stdin input to run.
fn run_prompt(ctx: &Context) -> Option<()> {
    // There are no break statements, so the loop has the bottom type.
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
            return None;
        }

        run(ctx, &line_of_code);

        ctx.unset_error();
    }
}

fn run_file(ctx: &Context, file_path: &str) -> Option<()> {
    let file_contents = fs::read_to_string(file_path).expect("invalid filepath");
    return run(ctx, &file_contents);
}

fn run(ctx: &Context, source_code: &str) -> Option<()> {
    let tokens = tokens::scan_tokens(ctx, source_code);
    if ctx.config.stop_after_scan_error && ctx.had_error() {
        return None;
    }

    let expr = ast::parse(ctx, &tokens)?;
    ctx.had_error().then_some(())?;

    println!("{}", expr.pretty_print());
    return Some(());
}
