use crate::token::Token;

pub enum Expr<'a> {
    Exp(BinaryExpr<'a>),
    Factor(BinaryExpr<'a>),
    Term(BinaryExpr<'a>),
    Number(NumberExpr<'a>),
}

pub struct NumberExpr<'a> {
    pub value: i64,
    pub tk: &'a Token,
}

pub struct BinaryExpr<'a> {
    pub left: Box<Expr<'a>>,
    pub operator_tk: &'a Token,
    pub right: Box<Expr<'a>>,
}
