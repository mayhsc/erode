use std::{iter::Peekable, str::CharIndices};

use crate::{
    error::ProgramError,
    token::{Literal, Token, TokenType, token_types::keywords},
};

#[derive(Debug)]
pub struct Scanner<'a> {
    source: &'a str,
    chars: Peekable<CharIndices<'a>>,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            chars: source.char_indices().peekable(),
            tokens: vec![],
            start: 0,
            current: 0,
            line: 1,
        }
    }

    pub fn scan_tokens(mut self) -> Result<Vec<Token>, ProgramError> {
        while !self.complete() {
            self.start = self.current;
            self.scan()?;
        }

        self.tokens
            .push(Token::new(TokenType::Eof, "", Literal::Nil, self.line));
        Ok(self.tokens)
    }

    fn scan(&mut self) -> Result<(), ProgramError> {
        let Some(char) = self.advance() else {
            return Ok(());
        };
        match char {
            '(' => self.add_token(TokenType::LeftParenthesis),
            ')' => self.add_token(TokenType::RightParenthesis),
            '{' => self.add_token(TokenType::LeftBrace),
            '}' => self.add_token(TokenType::RightBrace),
            ',' => self.add_token(TokenType::Comma),
            '.' => self.add_token(TokenType::Dot),
            '-' => self.add_token(TokenType::Minus),
            '+' => self.add_token(TokenType::Plus),
            ';' => self.add_token(TokenType::Semicolon),
            '*' => self.add_token(TokenType::Star),
            '?' => self.add_token(TokenType::QuestionMark),
            ':' => self.add_token(TokenType::Colon),
            '!' => {
                let token = if self.match_next('=') {
                    TokenType::BangEqual
                } else {
                    TokenType::Bang
                };
                self.add_token(token);
            }
            '=' => {
                let token = if self.match_next('=') {
                    TokenType::EqualEqual
                } else {
                    TokenType::Equal
                };
                self.add_token(token);
            }
            '<' => {
                let token = if self.match_next('=') {
                    TokenType::LessEqual
                } else {
                    TokenType::Less
                };
                self.add_token(token);
            }
            '>' => {
                let token = if self.match_next('=') {
                    TokenType::GreaterEqual
                } else {
                    TokenType::Greater
                };
                self.add_token(token);
            }
            '/' => {
                if self.match_next('/') {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.advance();
                    }
                } else if self.match_next('*') {
                    return self.match_multiline_comment();
                } else {
                    self.add_token(TokenType::Slash);
                }
            }
            ' ' | '\t' | '\r' => {}
            '"' => {
                return self.match_string();
            }
            '\n' => self.line += 1,
            _ if char.is_ascii_digit() => self.match_number(),
            _ if self.is_alpha(char) => self.match_identifier(),
            _ => {
                return Err(ProgramError::ScannerError {
                    line: self.line,
                    message: String::from("Unexpected character"),
                });
            }
        };

        Ok(())
    }

    fn match_next(&mut self, expected: char) -> bool {
        self.peek() == Some(expected) && {
            self.advance();
            true
        }
    }

    fn match_string(&mut self) -> Result<(), ProgramError> {
        let mut peek = self.peek();
        while peek != Some('"') {
            if peek == Some('\n') {
                self.line += 1;
            }
            self.advance();
            peek = self.peek();
        }

        if self.complete() {
            return Err(ProgramError::ScannerError {
                line: self.line,
                message: String::from("Unterminated string"),
            });
        }
        self.advance();
        self.add_token_with_literal(
            TokenType::String,
            Literal::String(self.source[self.start + 1..self.current - 1].to_owned()),
        );

        Ok(())
    }

    fn match_number(&mut self) {
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.advance();
        }

        if self.peek() == Some('.') && self.peek_next().is_some_and(|c| c.is_ascii_digit()) {
            self.advance();

            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.advance();
            }
        }

        self.add_token_with_literal(
            TokenType::Number,
            Literal::Number(self.current_lexeme().parse::<f64>().unwrap()),
        );
    }

    fn match_identifier(&mut self) {
        while self.peek().is_some_and(|c| self.is_alphanumeric(c)) {
            self.advance();
        }
        let lexeme = self.current_lexeme();
        let ttype = keywords()
            .get(lexeme)
            .copied()
            .unwrap_or(TokenType::Identifier);

        self.add_token(ttype);
    }
    fn match_multiline_comment(&mut self) -> Result<(), ProgramError> {
        let mut depth = 1;

        while depth > 0 {
            match (self.peek(), self.peek_next()) {
                (None, _) => {
                    return Err(ProgramError::ScannerError {
                        line: self.line,
                        message: String::from("Unterminated block comment"),
                    });
                }

                (Some('/'), Some('*')) => {
                    self.advance();
                    self.advance();
                    depth += 1;
                }

                (Some('*'), Some('/')) => {
                    self.advance();
                    self.advance();
                    depth -= 1;
                }

                (Some('\n'), _) => {
                    self.line += 1;
                    self.advance();
                }

                _ => {
                    self.advance();
                }
            }
        }

        Ok(())
    }
    fn add_token(&mut self, ttype: TokenType) {
        self.tokens.push(Token::new(
            ttype,
            self.current_lexeme(),
            Literal::Nil,
            self.line,
        ));
    }

    fn add_token_with_literal(&mut self, ttype: TokenType, literal: Literal) {
        self.tokens
            .push(Token::new(ttype, self.current_lexeme(), literal, self.line));
    }

    fn advance(&mut self) -> Option<char> {
        let (idx, ch) = self.chars.next()?;
        self.current = idx + ch.len_utf8();
        Some(ch)
    }

    fn current_lexeme(&self) -> &'a str {
        &self.source[self.start..self.current]
    }

    fn peek(&mut self) -> Option<char> {
        let peek = self.chars.peek().map(|&(_, ch)| ch);
        peek
    }

    fn peek_next(&self) -> Option<char> {
        let mut chars = self.chars.clone();
        chars.next()?;
        chars.next().map(|(_, c)| c)
    }

    fn complete(&self) -> bool {
        self.current >= self.source.len()
    }

    fn is_alpha(&self, c: char) -> bool {
        c.is_alphabetic() || c == '_'
    }

    fn is_alphanumeric(&self, c: char) -> bool {
        self.is_alpha(c) || c.is_ascii_digit()
    }
}
