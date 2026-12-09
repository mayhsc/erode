use crate::{
    error::ProgramError,
    expression::Expr,
    token::{Literal, Token},
};

pub struct Interpreter {}

impl Interpreter {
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

    pub fn match_unary(&self, operator: &Token, right: &Expr) -> Result<Literal, ProgramError> {
        todo!()
    }

    pub fn match_binary(
        &self,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<Literal, ProgramError> {
        todo!()
    }

    pub fn match_ternary(
        &self,
        condition: &Expr,
        then: &Expr,
        els: &Expr,
    ) -> Result<Literal, ProgramError> {
        todo!()
    }
}
