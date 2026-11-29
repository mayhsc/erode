use std::{env, process::ExitCode};

mod program;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut program = program::Program::new();

    match args.as_slice() {
        [] => {
            program.run_prompt();
        }
        [script] => {
            program.run_file(script);
        }
        _ => {
            eprintln!("Usage: erd [script]");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
