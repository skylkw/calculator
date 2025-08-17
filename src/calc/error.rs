use thiserror::Error;

pub type CalcResult<T> = Result<T, CalcError>;

#[derive(Debug, PartialEq, Error)]
pub enum CalcError {
    #[error("非法字符: {0}")]
    UnexpectedCharacter(char),
    #[error("无效操作符: {0}")]
    InvalidOperator(String),
}
