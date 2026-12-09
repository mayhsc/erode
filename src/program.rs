use std::{
    fs,
    io::{self, BufRead, Write},
};

use erode::{
    error::ProgramError::{self},
    parser::Parser,
    scanner::Scanner,
};

#[derive(Debug, Default)]
pub struct Program {
    error: bool,
}

impl Program {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn run_file(&self, path: &String) -> Option<ProgramError> {
        let source =
            fs::read_to_string(path).unwrap_or_else(|err| panic!("Failed to read {path}: {err}"));
        self.run(&source);
        if self.error {
            return Some(ProgramError::NotImplemented);
        };
        None
    }

    pub fn run_prompt(&mut self) {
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
                    self.run(&buffer);
                    self.error = false;
                    buffer.clear();
                }
                Err(error) => {
                    eprintln!("Error reading input: {}", error);
                    return;
                }
            }
        }
    }

    fn run(&self, source: &str) {
        let scanner = Scanner::new(source);
        match scanner.scan_tokens() {
            Ok(tokens) => {
                let mut parser = Parser::new(tokens);
                let expr = parser.parse();
                match expr {
                    Ok(expr) => println!("{}", expr),
                    Err(e) => self.error(e)
                }
            }
            Err(e) => self.error(e),
        }
    }

    fn error(&self, error: ProgramError) {
        match error {
            ProgramError::ScannerError { line, message } => {
                self.report(line, "", &message);
            }
            ProgramError::ParserError { token, message } => {
                self.report(token.line, "", &message);
            }
            ProgramError::NotImplemented => {}
        }
    }

    fn report(&self, line: usize, location: &str, message: &str) {
        eprintln!("{} on {} {}", message, line, location);
    }
}
