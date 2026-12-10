use std::{
    fs,
    io::{self, BufRead, Write},
};

use erode::{
    error::ProgramError::{self},
    interpreter::Interpreter,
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

    pub fn run_file(&mut self, path: &String) -> Option<ProgramError> {
        let source =
            fs::read_to_string(path).unwrap_or_else(|err| panic!("Failed to read {path}: {err}"));
        if let Err(e) = self.run(&source) {
            self.error(e);
        }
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
                    if let Err(e) = self.run(&buffer) {
                        self.error(e);
                    }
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

    fn run(&self, source: &str) -> Result<(), ProgramError> {
        let scanner = Scanner::new(source);
        let tokens = scanner.scan_tokens()?;
        let mut parser = Parser::new(tokens);
        let expr = parser.parse()?;

        let interpreter = Interpreter::new();
        let value = interpreter.evaluate(&expr)?;

        println!("{}", value);
        Ok(())
    }

    fn error(&mut self, error: ProgramError) {
        self.error = true;
        eprintln!("{error}");
        match error {
            ProgramError::InvalidTypeError { token: _, message: _ } => {
                
            }
            _ => {}
        }
    }
}
