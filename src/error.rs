use crate::token::Token;

#[derive(Debug)]
pub enum ProgramError {
    ScannerError { line: usize, message: String },
    ParserError { token: Token, message: String },
    NotImplemented,
}
