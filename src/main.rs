use std::{env, process::ExitCode};

use erode::{
    expression::Expr,
    token::{Literal, Token, TokenType},
};

mod program;

// fn main() -> ExitCode {
//     let args: Vec<String> = env::args().skip(1).collect();
//     let mut program = program::Program::new();

//     match args.as_slice() {
//         [] => {
//             program.run_prompt();
//         }
//         [script] => {
//             program.run_file(script);
//         }
//         _ => {
//             eprintln!("Usage: erd [script]");
//             return ExitCode::FAILURE;
//         }
//     }

//     ExitCode::SUCCESS
// }

fn main() {
    let expression = Expr::Binary {
        left: Box::new(Expr::Unary {
            operator: Token {
                ttype: TokenType::Minus,
                lexeme: "-".to_string(),
                literal: Literal::Nil,
                line: 1,
            },
            right: Box::new(Expr::Literal {
                value: Literal::Number(123.0),
            }),
        }),

        operator: Token {
            ttype: TokenType::Star,
            lexeme: "*".to_string(),
            literal: Literal::Nil,
            line: 1,
        },

        right: Box::new(Expr::Grouping {
            expression: Box::new(Expr::Literal {
                value: Literal::Number(45.67),
            }),
        }),
    };

    println!("{}", expression.to_rpn(&expression));
}
