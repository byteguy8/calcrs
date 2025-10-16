use crate::token::Token;
use crate::token::TokenLiteral;
use crate::token::TokenType;

pub enum LexerError {
    UnknownToken(char),
}

pub struct Lexer<'a> {
    line: u32,
    start: usize,
    current: usize,
    source: Option<&'a String>,
}

fn is_digit(c: char) -> bool {
    c >= '0' && c <= '9'
}

impl<'a> Lexer<'a> {
    pub fn new() -> Lexer<'a> {
        Lexer {
            line: 0,
            start: 0,
            current: 0,
            source: Option::None,
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.unwrap().len()
    }

    fn advance(&mut self) -> char {
        if self.is_at_end() {
            return '\0';
        }

        let c = self.source.unwrap().chars().nth(self.current).unwrap();

        self.current += 1;

        return c;
    }

    fn match_char(&mut self, c: char) -> bool {
        if c == self.peek() {
            self.advance();

            return true;
        }

        return false;
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            return '\0';
        }

        self.source.unwrap().chars().nth(self.current).unwrap()
    }

    fn create_token_l(&self, typ: TokenType, literal: Option<TokenLiteral>) -> Token {
        Token {
            line: self.line,
            offset_start: self.start,
            offset_end: self.current,
            typ: typ,
            lexeme: String::from(&self.source.unwrap()[self.start..self.current]),
            literal: literal,
        }
    }

    fn create_token_h(&self, typ: TokenType) -> Token {
        self.create_token_l(typ, Option::None)
    }

    fn number(&mut self) -> Token {
        while is_digit(self.peek()) {
            self.advance();
        }

        let literal = &self.source.unwrap()[self.start..self.current]
            .parse::<i64>()
            .unwrap();

        self.create_token_l(
            TokenType::Number,
            Option::Some(TokenLiteral::Number(*literal)),
        )
    }

    pub fn lex(&mut self, input: &'a String) -> Result<Vec<Token>, LexerError> {
        self.line = 1;
        self.source = Option::Some(input);

        let mut tokens: Vec<Token> = Vec::new();

        while !self.is_at_end() {
            let c = self.advance();

            match c {
                ' ' => {}
                '\t' => {}
                '\n' => self.line += 1,
                '+' => tokens.push(self.create_token_h(TokenType::Plus)),
                '-' => tokens.push(self.create_token_h(TokenType::Minus)),
                '*' => {
                    if self.match_char('*') {
                        tokens.push(self.create_token_h(TokenType::DoubleAsterisk))
                    } else {
                        tokens.push(self.create_token_h(TokenType::Asterisk))
                    }
                }
                '/' => tokens.push(self.create_token_h(TokenType::Slash)),
                '(' => tokens.push(self.create_token_h(TokenType::LeftParen)),
                ')' => tokens.push(self.create_token_h(TokenType::RightParen)),
                _ => {
                    if is_digit(c) {
                        tokens.push(self.number());
                    } else {
                        return Result::Err(LexerError::UnknownToken(c));
                    }
                }
            };

            self.start = self.current;
        }

        tokens.push(Token {
            line: self.line,
            offset_start: self.current,
            offset_end: self.current,
            typ: TokenType::Eof,
            lexeme: String::from("EOF"),
            literal: Option::None,
        });

        Result::Ok(tokens)
    }
}
