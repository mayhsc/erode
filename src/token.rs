use core::fmt;
use std::fmt::write;

use crate::token::token_types::{Literal, TokenType};

mod token_types;

#[derive(Debug)]
pub struct Token {
    ttype: TokenType,
    lexeme: String,
    literal: Literal,
    line: usize,
}

impl Token {
    fn new(ttype: TokenType, lexeme: String, literal: Literal, line: usize) -> Self {
        Self {
            ttype,
            lexeme,
            literal,
            line,
        }
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\" \"{}\" \"{}", self.ttype, self.lexeme, self.literal)
    }
}
