use super::*;

#[error_code]
pub enum Errors {
    #[msg("Invalid argument passed.")]
    InvalidArgument,

    #[msg("Insufficient funds for the operation.")]
    InsufficientFunds,

    #[msg("Transfer amount must be greater than zero")]
    NonZero,

    #[msg("Insufficient tokens for the operation.")]
    InsufficientTokens,

    #[msg("An overflow occurred.")]
    Overflow,

    #[msg("Operation failed due to an unexpected error.")]
    UnexpectedError,
}
