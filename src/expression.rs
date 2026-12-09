use std::fmt::Display;

use crate::token::{
    Literal::{self},
    Token,
};

pub enum Expr {
    Ternary {
        condition: Box<Expr>,
        then: Box<Expr>,
        els: Box<Expr>,
    },
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },
    Grouping {
        expression: Box<Expr>,
    },
    Literal {
        value: Literal,
    },
    Unary {
        operator: Token,
        right: Box<Expr>,
    },
}

impl Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.visit(self))
    }
}

impl Expr {
    pub fn visit(&self, expr: &Expr) -> String {
        match expr {
            Expr::Ternary {
                condition,
                then,
                els,
            } => format!("(?: {} {} {})", condition, then, els),
            Expr::Binary {
                left,
                operator,
                right,
            } => self.parenthesize(&operator.lexeme, &[left, right]),
            Expr::Grouping { expression } => self.parenthesize("group", &[expression]),
            Expr::Literal { value } => value.to_string(),
            Expr::Unary { operator, right } => self.parenthesize(&operator.lexeme, &[right]),
        }
    }

    fn parenthesize(&self, name: &str, exprs: &[&Expr]) -> String {
        let mut out = format!("({name}");
        for expr in exprs {
            out.push(' ');
            out.push_str(&self.visit(expr));
        }
        out.push(')');
        out
    }

    pub fn to_rpn(&self, expr: &Expr) -> String {
        match expr {
            Expr::Ternary {
                condition,
                then,
                els,
            } => format!("( {} {} {} ?:)", condition, then, els),

            Expr::Binary {
                left,
                operator,
                right,
            } => self.format_rpn_expression(&operator.lexeme, &[left, right]),
            Expr::Grouping { expression } => self.to_rpn(expression),
            Expr::Literal { value } => value.to_string(),
            Expr::Unary { operator, right } => {
                self.format_rpn_expression(&operator.lexeme, &[right])
            }
        }
    }

    fn format_rpn_expression(&self, name: &str, exprs: &[&Expr]) -> String {
        let mut out = format!("");
        for expr in exprs {
            out.push_str(&self.to_rpn(expr));
            out.push(' ');
        }
        out.push_str(name);
        out
    }
}
