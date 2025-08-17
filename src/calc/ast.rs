use rust_decimal::{Decimal, MathematicalOps};

#[derive(Debug, PartialEq, Clone)]
pub enum Node {
    Add(Box<Node>, Box<Node>),
    Subtract(Box<Node>, Box<Node>),
    Multiply(Box<Node>, Box<Node>),
    Divide(Box<Node>, Box<Node>),
    Negative(Box<Node>),
    Power(Box<Node>, Box<Node>),
    Number(Decimal),
}

impl Node {
    pub fn eval(&mut self) -> Decimal {
        use Node::*;
        match self {
            Add(left, right) => left.eval() + right.eval(),
            Subtract(left, right) => left.eval() - right.eval(),
            Multiply(left, right) => left.eval() * right.eval(),
            Divide(left, right) => left.eval() / right.eval(),
            Negative(expr) => -expr.eval(),
            Power(base, exponent) => base.eval().powd(exponent.eval()),
            Number(value) => *value,
        }
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::dec;

    #[test]
    fn test_node_eval() {
        let mut node = Node::Add(
            Box::new(Node::Number(dec!(1))),
            Box::new(Node::Multiply(
                Box::new(Node::Number(dec!(2))),
                Box::new(Node::Subtract(
                    Box::new(Node::Negative(Box::new(Node::Number(dec!(5))))),
                    Box::new(Node::Number(dec!(5))),
                )),
            )),
        );
        assert_eq!(node.eval(), dec!(1) + dec!(2) * (dec!(-5) - dec!(5)));
    }
}