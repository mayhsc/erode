use std::{fmt};

use crate::token::Token;

#[derive(Debug)]
pub enum ProgramError {
    ScannerError { line: usize, message: String },
    ParserError { token: Token, message: String },
    InvalidTypeError { token: Token, message: String },
    NotImplemented,
}

impl fmt::Display for ProgramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProgramError::ScannerError { line, message } => {
                write!(f, "{} on line {}", message, line)
            }
            ProgramError::ParserError { token, message } => {
                write!(f, "{} on line {}", message, token.line)
            }
            ProgramError::InvalidTypeError { token, message } => {
                write!(f, "{} on line {}", message, token.line)
            }
            ProgramError::NotImplemented => {
                write!(f, "Not implemented")
            }
        }
    }
}

impl std::error::Error for ProgramError {}

