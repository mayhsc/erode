use crate::{
    error::ProgramError,
    expression::Expr,
    token::{
        Literal::{self},
        Token, TokenType,
    },
};

pub struct Interpreter {}

impl Interpreter {
    pub fn new() -> Self {
        Self {}
    }

    pub fn evaluate(&self, expr: &Expr) -> Result<Literal, ProgramError> {
        match expr {
            Expr::Literal { value } => Ok(value.clone()),
            Expr::Grouping { expression } => self.evaluate(expression),
            Expr::Unary { operator, right } => self.match_unary(operator, right),
            Expr::Binary {
                left,
                operator,
                right,
            } => self.match_binary(left, operator, right),
            Expr::Ternary {
                condition,
                then,
                els,
            } => self.match_ternary(condition, then, els),
        }
    }

    fn match_unary(&self, operator: &Token, right: &Expr) -> Result<Literal, ProgramError> {
        let right = self.evaluate(right)?;

        match operator.ttype {
            TokenType::Minus => match right {
                Literal::Number(n) => Ok(Literal::Number(-n)),
                _ => Err(ProgramError::RuntimeError {
                    token: operator.clone(),
                    message: format!("Negation is not supported by {}", right),
                }),
            },
            TokenType::Bang => Ok(Literal::Boolean(self.is_truthy(&right))),
            _ => unreachable!(),
        }
    }

    fn is_truthy(&self, value: &Literal) -> bool {
        !matches!(value, Literal::Nil | Literal::Boolean(false))
    }

    fn match_binary(
        &self,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<Literal, ProgramError> {
        let left = self.evaluate(left)?;
        let right = self.evaluate(right)?;

        match (&left, &right, operator.ttype) {
            (_, _, TokenType::EqualEqual) => Ok(Literal::Boolean(left == right)),
            (_, _, TokenType::BangEqual) => Ok(Literal::Boolean(left != right)),
            (Literal::Number(a), Literal::Number(b), TokenType::Plus) => Ok(Literal::Number(a + b)),
            (Literal::Number(a), Literal::Number(b), TokenType::Minus) => {
                Ok(Literal::Number(a - b))
            }
            (Literal::Number(a), Literal::Number(b), TokenType::Star) => Ok(Literal::Number(a * b)),
            (Literal::Number(a), Literal::Number(b), TokenType::Slash) => {
                if *b == 0.0 {
                    Err(ProgramError::RuntimeError {
                        token: operator.clone(),
                        message: String::from("Division by zero attempted"),
                    })
                } else {
                    Ok(Literal::Number(a / b))
                }
            }
            (Literal::Number(a), Literal::Number(b), TokenType::Greater) => {
                Ok(Literal::Boolean(a > b))
            }
            (Literal::Number(a), Literal::Number(b), TokenType::Less) => {
                Ok(Literal::Boolean(a < b))
            }
            (Literal::Number(a), Literal::Number(b), TokenType::GreaterEqual) => {
                Ok(Literal::Boolean(a >= b))
            }
            (Literal::Number(a), Literal::Number(b), TokenType::LessEqual) => {
                Ok(Literal::Boolean(a <= b))
            }
            (Literal::String(a), Literal::String(b), TokenType::Plus) => {
                Ok(Literal::String(format!("{}{}", a, b)))
            }
            _ => Err(ProgramError::RuntimeError {
                token: operator.clone(),
                message: format!(
                    "Incompatible types {} & {} used for operation {}",
                    left, right, operator
                ),
            }),
        }
    }

    fn match_ternary(
        &self,
        condition: &Expr,
        then: &Expr,
        els: &Expr,
    ) -> Result<Literal, ProgramError> {
        let res = self.evaluate(condition)?;
        if self.is_truthy(&res) {
            self.evaluate(then)
        } else {
            self.evaluate(els)
        }
    }
}
