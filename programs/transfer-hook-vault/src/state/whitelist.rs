use anchor_lang::prelude::*;

#[account]
pub struct WhitelistEntry {
    pub user: Pubkey,
    pub allowed_amount: u64,
    pub bump: u8,
}

impl WhitelistEntry {
    pub const LEN: usize =
        8 + 
        32 + 
        8 + 
        1; 
}