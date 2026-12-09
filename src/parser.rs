use std::{iter::Peekable, vec::IntoIter};

use crate::{
    error::ProgramError,
    expression::Expr,
    token::{Literal, Token, TokenType},
};

pub struct Parser {
    tokens: Peekable<IntoIter<Token>>,
    prev: Option<Token>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens: tokens.into_iter().peekable(),
            prev: None,
        }
    }

    pub fn parse(&mut self) -> Result<Expr, ProgramError> {
        let expr = self.expression()?;

        if !self.check(&TokenType::Eof) {
            return Err(ProgramError::ParserError {
                token: self.peek().unwrap().clone(),
                message: String::from("Unexpected token after expression"),
            });
        }

        Ok(expr)
    }

    fn expression(&mut self) -> Result<Expr, ProgramError> {
        return self.comma();
    }

    fn comma(&mut self) -> Result<Expr, ProgramError> {
        let mut expr: Expr = self.equality()?;

        while self.scan(&[TokenType::Comma]) {
            let op = self.previous();
            let right: Expr = self.equality()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator: op,
                right: Box::new(right),
            }
        }

        Ok(expr)
    }

    fn equality(&mut self) -> Result<Expr, ProgramError> {
        let mut expr: Expr = self.ternary()?;

        while self.scan(&[TokenType::EqualEqual, TokenType::BangEqual]) {
            let op = self.previous();
            let right: Expr = self.ternary()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator: op,
                right: Box::new(right),
            }
        }

        Ok(expr)
    }

    fn ternary(&mut self) -> Result<Expr, ProgramError> {
        let condition = self.comparison()?;

        if self.scan(&[TokenType::QuestionMark]) {
            let then = self.comparison()?;

            self.consume(TokenType::Colon, "Expected ':' after then expression")?;

            let els = self.ternary()?;

            return Ok(Expr::Ternary {
                condition: Box::new(condition),
                then: Box::new(then),
                els: Box::new(els),
            });
        }

        Ok(condition)
    }

    fn comparison(&mut self) -> Result<Expr, ProgramError> {
        let mut expr = self.term()?;

        while self.scan(&[
            TokenType::Greater,
            TokenType::GreaterEqual,
            TokenType::Less,
            TokenType::LessEqual,
        ]) {
            let op: Token = self.prev.take().unwrap();
            let right: Expr = self.term()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator: op,
                right: Box::new(right),
            }
        }

        Ok(expr)
    }

    fn term(&mut self) -> Result<Expr, ProgramError> {
        let mut expr = self.factor()?;

        while self.scan(&[TokenType::Minus, TokenType::Plus]) {
            let op: Token = self.previous();
            let right: Expr = self.factor()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator: op,
                right: Box::new(right),
            }
        }

        Ok(expr)
    }

    fn factor(&mut self) -> Result<Expr, ProgramError> {
        let mut expr = self.unary()?;

        while self.scan(&[TokenType::Star, TokenType::Slash]) {
            let op: Token = self.previous();
            let right: Expr = self.unary()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator: op,
                right: Box::new(right),
            }
        }

        Ok(expr)
    }

    fn unary(&mut self) -> Result<Expr, ProgramError> {
        if self.scan(&[TokenType::Bang, TokenType::Minus]) {
            let op = self.previous();
            let right = self.unary()?;
            return Ok(Expr::Unary {
                operator: op,
                right: Box::new(right),
            });
        }

        return self.primary();
    }

    fn primary(&mut self) -> Result<Expr, ProgramError> {
        if self.scan(&[TokenType::False]) {
            return Ok(Expr::Literal {
                value: Literal::Boolean(false),
            });
        }

        if self.scan(&[TokenType::True]) {
            return Ok(Expr::Literal {
                value: Literal::Boolean(true),
            });
        }

        if self.scan(&[TokenType::Nil]) {
            return Ok(Expr::Literal {
                value: Literal::Nil,
            });
        }

        if self.scan(&[TokenType::Number, TokenType::String]) {
            let token = self.prev.take().unwrap();
            return Ok(Expr::Literal {
                value: token.literal,
            });
        }

        if self.scan(&[TokenType::LeftParenthesis]) {
            let expr = self.expression()?;
            self.consume(TokenType::RightParenthesis, "Expect ')' after expression.")?;

            return Ok(Expr::Grouping {
                expression: Box::new(expr),
            });
        }

        Err(ProgramError::ParserError {
            token: self.peek().unwrap().clone(),
            message: String::from("Unexpected token encountered"),
        })
    }

    fn scan(&mut self, types: &[TokenType]) -> bool {
        for ttype in types {
            if self.check(ttype) {
                self.advance();
                return true;
            }
        }

        false
    }

    fn consume(&mut self, ttype: TokenType, msg: &str) -> Result<Token, ProgramError> {
        if self.check(&ttype) {
            return Ok(self.advance());
        }

        Err(ProgramError::ParserError {
            token: self.peek().unwrap().clone(),
            message: msg.to_string(),
        })
    }

    fn synchronize(&mut self) {
        self.advance();
        while self.peek().is_some() {
            if self.previous().ttype == TokenType::Semicolon {
                return;
            }

            if matches!(
                self.peek().unwrap().ttype,
                TokenType::Class
                    | TokenType::Fun
                    | TokenType::Var
                    | TokenType::For
                    | TokenType::If
                    | TokenType::While
                    | TokenType::Print
                    | TokenType::Return
            ) {
                return;
            }
            self.advance();
        }
    }

    fn check(&mut self, ttype: &TokenType) -> bool {
        self.peek().is_some_and(|t| t.ttype == *ttype)
    }

    fn peek(&mut self) -> Option<&Token> {
        self.tokens.peek()
    }

    fn previous(&mut self) -> Token {
        self.prev.clone().expect("No previous token")
    }

    fn advance(&mut self) -> Token {
        self.prev = self.tokens.next();
        self.previous()
    }
}
