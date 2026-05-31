use anchor_lang::prelude::*;

#[account]
pub struct VaultState{
    pub authoriy: Pubkey,
    pub mint : Pubkey,
    pub vault_pda : Pubkey,
    pub bump : u8,
}

impl VaultState{
    pub const LEN : usize = 
    8+
    32+
    32+
    32+
    1;
}