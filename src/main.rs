use std::io::Write;

use expr::*;
use lexer::Lexer;
use parser::{Parser, ParserError};
use token::TokenType;

mod expr;
mod lexer;
mod macros;
mod parser;
mod token;

enum InterpretError {
    DivisionByZero,
    IllegalOperator(String),
    IllegalOperand(String),
    Overflow,
}

fn interpret(expr: &Expr) -> Result<i64, InterpretError> {
    let value = match expr {
        Expr::Number(value) => value.value,
        Expr::Term(value) => {
            let left = interpret(&value.left);
            let right = interpret(&value.right);
            let operator_tk = value.operator_tk;

            match operator_tk.typ {
                TokenType::Plus => {
                    let left = rgetoret!(left);
                    let right = rgetoret!(right);

                    match left.checked_add(right) {
                        Some(value) => value,
                        None => return Result::Err(InterpretError::Overflow),
                    }
                }
                TokenType::Minus => {
                    let left = rgetoret!(left);
                    let right = rgetoret!(right);

                    match left.checked_sub(right) {
                        Some(value) => value,
                        None => return Result::Err(InterpretError::Overflow),
                    }
                }
                _ => {
                    let lexeme = operator_tk.lexeme.clone();

                    return Result::Err(InterpretError::IllegalOperator(lexeme));
                }
            }
        }
        Expr::Factor(value) => {
            let left = interpret(&value.left);
            let right = interpret(&value.right);
            let operator_tk = value.operator_tk;

            match operator_tk.typ {
                TokenType::Asterisk => {
                    let left = rgetoret!(left);
                    let right = rgetoret!(right);

                    match left.checked_mul(right) {
                        Some(value) => value,
                        None => return Result::Err(InterpretError::Overflow),
                    }
                }
                TokenType::Slash => {
                    let left = rgetoret!(left);
                    let right = rgetoret!(right);

                    if right == 0 {
                        return Result::Err(InterpretError::DivisionByZero);
                    }

                    match left.checked_div(right) {
                        Some(value) => value,
                        None => return Result::Err(InterpretError::Overflow),
                    }
                }
                _ => {
                    let lexeme = operator_tk.lexeme.clone();

                    return Result::Err(InterpretError::IllegalOperator(lexeme));
                }
            }
        }
        Expr::Exp(value) => {
            let left = interpret(&value.left);
            let right = interpret(&value.right);
            let operator_tk = value.operator_tk;

            match operator_tk.typ {
                TokenType::DoubleAsterisk => {
                    let left = rgetoret!(left);
                    let right = rgetoret!(right);
                    let mut result: i64 = 1;

                    if right < 0 {
                        let err = InterpretError::IllegalOperand(String::from(
                            "Exponent cannot be negative",
                        ));

                        return Result::Err(err);
                    }

                    for _i in 0..right {
                        result = match result.checked_mul(left) {
                            Some(value) => value,
                            None => return Result::Err(InterpretError::Overflow),
                        }
                    }

                    result
                }
                _ => {
                    let lexeme = operator_tk.lexeme.clone();

                    return Result::Err(InterpretError::IllegalOperator(lexeme));
                }
            }
        }
    };

    Result::Ok(value)
}

fn main() {
    loop {
        let mut input = String::new();

        print!("> ");

        match std::io::stdout().flush() {
            Ok(_) => {}
            Err(error) => {
                eprintln!("\tIO ERROR:\n\t\t{}", error);

                continue;
            }
        }

        match std::io::stdin().read_line(&mut input) {
            Ok(count) => {
                if count == 0 {
                    continue;
                }
            }
            Err(error) => {
                eprintln!("\tIO ERROR:\n\t\t{}", error);

                continue;
            }
        }

        let mut lx = Lexer::new();
        let mut parser = Parser::new();
        let tokens = match lx.lex(&input) {
            Ok(value) => value,
            Err(error) => match error {
                lexer::LexerError::UnknownToken(value) => {
                    eprintln!("  --### LEXER ERROR ###--\n    Unknown token '{}'", value);

                    continue;
                }
            },
        };

        let expr = match parser.parse(&tokens) {
            Ok(value) => value,
            Err(error) => {
                match error {
                    ParserError::Internal(error) => {
                        eprintln!("  --### PARSER ERROR (INTERNAL) ###--:\n    {}", error);
                    }
                    ParserError::UnexpectedToken(err) => {
                        let err_msg = err
                            .msg
                            .unwrap_or(format!("Unexpected token: '{}'", err.lexeme));

                        eprintln!("  --### PARSER ERROR ###--\n    {}", err_msg)
                    }
                }

                continue;
            }
        };

        let result = match interpret(&expr) {
            Ok(value) => value,
            Err(err) => {
                match err {
                    InterpretError::DivisionByZero => {
                        eprintln!(
                            "  --### INTERPRETER ERROR ###--\n    Division by zero not defined"
                        )
                    }
                    InterpretError::IllegalOperator(value) => {
                        eprintln!(
                            "  --### INTERPRETER ERROR (INTERNAL) ###--\n    Illegal operator: '{}'",
                            value
                        )
                    }
                    InterpretError::IllegalOperand(value) => {
                        eprintln!("  --### INTERPRETER ERROR ###--\n    {}", value)
                    }
                    InterpretError::Overflow => {
                        eprintln!("  --### INTERPRETER ERROR ###--\n    Overflow")
                    }
                }

                continue;
            }
        };

        println!("= {}", result)
    }
}
