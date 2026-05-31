use anchor_lang::prelude::*;

#[error_code]
pub enum VaultError{
    #[msg("user not whitelisted")]
    NotWhitelisted,
     #[msg("Transfer amount exceeded")]
    AmountExceeded,

    #[msg("Invalid whitelist PDA")]
    InvalidWhitelist,

    #[msg("Unauthorized")]
    Unauthorized,
}