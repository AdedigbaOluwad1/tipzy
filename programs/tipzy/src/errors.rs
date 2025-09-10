use super::*;

#[error_code]
pub enum Errors {
    #[msg("Invalid argument passed.")]
    InvalidArgument,

    #[msg("Insufficient funds for the operation.")]
    InsufficientFunds,

    #[msg("Insufficient tokens for the operation.")]
    InsufficientTokens,

    #[msg("An overflow occurred.")]
    Overflow,

    #[msg("Unauthorized access.")]
    Unauthorized,

    #[msg("Invalid token pair provided.")]
    InvalidTokenPair,

    #[msg("The provided input value is out of range.")]
    OutOfRange,

    #[msg("Liquidity is not sufficient for the swap.")]
    InsufficientLiquidity,

    #[msg("Operation failed due to an unexpected error.")]
    UnexpectedError,
}
