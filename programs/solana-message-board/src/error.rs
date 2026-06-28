use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Message content exceeds maximum length of 280 characters")]
    MessageTooLong,
    #[msg("Message content cannot be empty")]
    MessageEmpty,
}
