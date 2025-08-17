use rust_decimal::Decimal;
use std::iter::Peekable;
use std::str::Chars;
use std::str::FromStr;

use crate::calc::token::Token;

pub struct Tokenizer<'a> {
    expression: Peekable<Chars<'a>>,
    reached_end: bool,
    unexpected_char: Option<char>,
}

impl<'a> Tokenizer<'a> {
    pub fn new(expression: &'a str) -> Self {
        Self {
            expression: expression.chars().peekable(),
            reached_end: false,
            unexpected_char: None,
        }
    }

    pub fn get_unexpected_char(&self) -> Option<char> {
        self.unexpected_char
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        if self.reached_end {
            return None;
        }

        while let Some(current_char) = self.expression.next() {
            match current_char {
                '+' => return Some(Token::Add),
                '-' => return Some(Token::Subtract),
                '*' => return Some(Token::Multiply),
                '/' => return Some(Token::Divide),
                '^' => return Some(Token::Caret),
                '(' => return Some(Token::LeftParen),
                ')' => return Some(Token::RightParen),
                '0'..='9' | '.' => {
                    // 处理数字
                    let mut number_str = current_char.to_string();
                    while let Some(next_char) =
                        self.expression.next_if(|&c| c.is_ascii_digit() || c == '.')
                    {
                        number_str.push(next_char);
                    }
                    if let Ok(number) = Decimal::from_str(&number_str) {
                        return Some(Token::Number(number));
                    } else {
                        self.unexpected_char = Some(current_char);
                        return None;
                    }
                }
                _ if current_char.is_whitespace() => continue,
                _ => {
                    self.unexpected_char = Some(current_char);
                    return None;
                }
            }
        }

        self.reached_end = true;
        Some(Token::Eof)
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::dec;

    use super::*;

    #[test]
    fn test_tokenizer() {
        let input = "3 + 5 * (2 - 80)";
        let tokenizer = Tokenizer::new(input);

        assert_eq!(
            tokenizer.collect::<Vec<Token>>(),
            vec![
                Token::Number(dec!(3)),
                Token::Add,
                Token::Number(dec!(5)),
                Token::Multiply,
                Token::LeftParen,
                Token::Number(dec!(2)),
                Token::Subtract,
                Token::Number(dec!(80)),
                Token::RightParen,
                Token::Eof,
            ]
        );
    }
}
