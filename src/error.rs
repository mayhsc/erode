use crate::token::Token;

pub enum ProgramError {
    ScannerError { line: usize, message: String },
    ParserError { token: Token, message: String },
    NotImplemented,
}
