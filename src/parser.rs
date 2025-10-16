use crate::expr::{BinaryExpr, Expr, NumberExpr};
use crate::rgetoret;
use crate::token::{
    Token, TokenLiteral,
    TokenType::{self, *},
};

#[derive(Debug)]
pub struct UnexpectedTokenError {
    pub lexeme: String,
    pub msg: Option<String>,
}

#[derive(Debug)]
pub enum ParserError {
    Internal(String),
    UnexpectedToken(UnexpectedTokenError),
}

pub struct Parser<'a> {
    current: usize,
    tokens: Option<&'a Vec<Token>>,
}

impl<'a> Parser<'a> {
    pub fn new() -> Parser<'a> {
        Parser {
            current: 0,
            tokens: Option::None,
        }
    }

    fn is_at_end(&self) -> bool {
        let tks = self.tokens.unwrap();

        match tks[self.current].typ {
            Eof => true,
            _ => false,
        }
    }

    fn peek(&mut self) -> Result<&'a Token, ParserError> {
        if self.current >= self.tokens.unwrap().len() {
            let err_msg = String::from("Unexpected end of token stream");
            let err = ParserError::Internal(err_msg);

            return Result::Err(err);
        }

        let tks = self.tokens.unwrap();
        let tk = &tks[self.current];

        Result::Ok(tk)
    }

    fn previous(&mut self) -> Result<&'a Token, ParserError> {
        if self.current == 0 {
            let err_msg = String::from("Cannot go previous at start");
            let err = ParserError::Internal(err_msg);

            return Result::Err(err);
        }

        let tks = self.tokens.unwrap();
        let tk = &tks[self.current - 1];

        Result::Ok(tk)
    }

    fn advance(&mut self) -> Result<&'a Token, ParserError> {
        if self.is_at_end() {
            let err_msg = String::from("Unexpected end of token stream");
            let err = ParserError::Internal(err_msg);

            return Result::Err(err);
        }

        let tks = self.tokens.unwrap();
        let tk = &tks[self.current];

        self.current += 1;

        Result::Ok(tk)
    }

    fn match_typ(&mut self, types: &[TokenType]) -> bool {
        let current_tk = self.peek().unwrap();

        for token_type in types {
            if *token_type == current_tk.typ {
                self.advance();

                return true;
            }
        }

        false
    }

    fn consume(&mut self, typ: TokenType, err_msg: String) -> Result<&'a Token, ParserError> {
        let current_tk = rgetoret!(self.peek());

        if current_tk.typ == typ {
            self.advance();

            return Result::Ok(current_tk);
        }

        let err = UnexpectedTokenError {
            lexeme: current_tk.lexeme.clone(),
            msg: Option::Some(err_msg),
        };

        Result::Err(ParserError::UnexpectedToken(err))
    }

    fn parse_expr(&mut self) -> Result<Expr<'a>, ParserError> {
        return self.parse_term_expr();
    }

    fn parse_term_expr(&mut self) -> Result<Expr<'a>, ParserError> {
        let mut left = rgetoret!(self.parse_factor_expr());

        while self.match_typ(&[Plus, Minus]) {
            let operator = rgetoret!(self.previous());
            let right = rgetoret!(self.parse_factor_expr());

            left = Expr::Term(BinaryExpr {
                left: Box::new(left),
                operator_tk: operator,
                right: Box::new(right),
            });
        }

        Result::Ok(left)
    }

    fn parse_factor_expr(&mut self) -> Result<Expr<'a>, ParserError> {
        let mut left = rgetoret!(self.parse_exp_expr());

        while self.match_typ(&[Asterisk, Slash]) {
            let operator = rgetoret!(self.previous());
            let right = rgetoret!(self.parse_exp_expr());

            left = Expr::Factor(BinaryExpr {
                left: Box::new(left),
                operator_tk: operator,
                right: Box::new(right),
            });
        }

        Result::Ok(left)
    }

    fn parse_exp_expr(&mut self) -> Result<Expr<'a>, ParserError> {
        let mut left = rgetoret!(self.parse_primary_expr());

        while self.match_typ(&[DoubleAsterisk]) {
            let operator = rgetoret!(self.previous());
            let right = rgetoret!(self.parse_primary_expr());

            left = Expr::Exp(BinaryExpr {
                left: Box::new(left),
                operator_tk: operator,
                right: Box::new(right),
            });
        }

        Result::Ok(left)
    }

    fn parse_primary_expr(&mut self) -> Result<Expr<'a>, ParserError> {
        if self.match_typ(&[Number]) {
            let prev_tk = rgetoret!(self.previous());
            let value = match prev_tk.literal.as_ref().unwrap() {
                TokenLiteral::Number(value) => value,
                _ => {
                    let err_msg = String::from("Unexpected literal value");
                    let error = ParserError::Internal(err_msg);

                    return Result::Err(error);
                }
            };

            let number_expr = NumberExpr {
                value: *value,
                tk: prev_tk,
            };
            let expr = Expr::Number(number_expr);

            return Result::Ok(expr);
        }

        if self.match_typ(&[LeftParen]) {
            let expr = rgetoret!(self.parse_expr());

            let current_tk = rgetoret!(self.peek());
            let err_msg = format!(
                "Expect enclosing ')' token, but got: '{}'",
                current_tk.lexeme
            );

            rgetoret!(self.consume(RightParen, err_msg));

            return Result::Ok(expr);
        }

        let current_tk = rgetoret!(self.peek());
        let err_msg = format!("Expect 'number, but got: '{}'", current_tk.lexeme);
        let error = UnexpectedTokenError {
            lexeme: current_tk.lexeme.clone(),
            msg: Option::Some(err_msg),
        };

        Result::Err(ParserError::UnexpectedToken(error))
    }

    pub fn parse(&mut self, tokens: &'a Vec<Token>) -> Result<Expr<'a>, ParserError> {
        self.current = 0;
        self.tokens = Option::Some(tokens);

        return self.parse_expr();
    }
}
