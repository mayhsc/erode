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
            return match program.run_file(script) {
                Some(_) => ExitCode::FAILURE,
                None => ExitCode::SUCCESS,
            };
        }
        _ => {
            eprintln!("Usage: erd [script]");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
