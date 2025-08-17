use rust_decimal::Decimal;

use crate::calc::error::CalcResult;

mod ast;
mod error;
mod token;
mod tokenizer;
mod parser;



pub fn calculate(expression: &str) -> CalcResult<Decimal> {
    let mut parser = parser::Parser::new(expression)?;
    let mut ast = parser.parse()?;
    Ok(ast.eval())
}



#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;

    #[test]
    fn test_calculate() {
        let result = calculate("1 + 2 * (-5 - 5)").unwrap();
        assert_eq!(result, dec!(-19));

    }

    #[test]
    fn test_invalid_expression() {
        let result = calculate("1 + 2 * (3 + )");
        assert!(result.is_err());
    }
}