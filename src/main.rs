use std::{
    env, fs,
    io::{self, BufRead, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.as_slice() {
        [] => {
            run_prompt();
        }
        [script] => {
            run_file(script);
        }
        _ => {
            eprintln!("Usage: erd [script]");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}

fn run_file(path: &String) {
    let source =
        fs::read_to_string(path).unwrap_or_else(|err| panic!("Failed to read {path}: {err}"));
    run(&source);
}

fn run_prompt() {
    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    let mut buffer = String::new();

    print!("\x1B[2J\x1B[1;1H");
    loop {
        print!(">> ");
        stdout.flush().unwrap();

        match stdin.read_line(&mut buffer) {
            Ok(0) => return,
            Ok(_) => {
                run(&buffer);
                buffer.clear();
            }
            Err(error) => {
                eprintln!("Error reading input: {}", error);
                return;
            }
        }
    }
}

fn run(source: &str) {
    println!("{source}")
}
