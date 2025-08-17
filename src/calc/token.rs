use std::fmt::Display;

use rust_decimal::Decimal;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Token {
    Add,         // +
    Subtract,    // -
    Multiply,    // *
    Divide,      // /
    Caret,       // ^
    LeftParen,   // (
    RightParen,  // )
    Number(Decimal), // 42.0
    Eof,         // End of file/input
}
#[derive(Debug, PartialEq, PartialOrd, Clone, Copy)]
pub enum OperatorPrecedence {
    Default,          // Default precedence
    AddOrSubtract,    // + or -
    MultiplyOrDivide, // * or /
    Power,            // ^
    Negative,         // Unary minus
}

impl Token {
    pub fn get_precedence(&self) -> OperatorPrecedence {
        use OperatorPrecedence::*;
        use Token::*;
        match self {
            Add | Subtract => AddOrSubtract,
            Multiply | Divide => MultiplyOrDivide,
            Caret => Power,
            _ => Default,
        }
    }
}


impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Token::*;
        match self {
            Add => write!(f, "+"),
            Subtract => write!(f, "-"),
            Multiply => write!(f, "*"),
            Divide => write!(f, "/"),
            Caret => write!(f, "^"),
            LeftParen => write!(f, "("),
            RightParen => write!(f, ")"),
            Number(n) => write!(f, "{n}"),
            Eof => write!(f, "EOF"),
        }
    }
}
