#[repr(u8)]
#[derive(Debug, PartialEq)]
pub enum TokenType {
    Plus,
    Minus,
    Slash,
    Asterisk,
    DoubleAsterisk,
    LeftParen,
    RightParen,
    Number,
    Eof,
}

#[derive(Debug)]
pub enum TokenLiteral {
    Number(i64),
}

#[derive(Debug)]
pub struct Token {
    pub line: u32,
    pub offset_start: usize,
    pub offset_end: usize,
    pub typ: TokenType,
    pub lexeme: String,
    pub literal: Option<TokenLiteral>,
}
