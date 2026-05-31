use anchor_lang::prelude::*;

use crate::{
    constant::*,
    state::*,
};
#[derive(Accounts)] 
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = VaultState::LEN,
        seeds = [
            VAULT_SEED,
            mint.key().as_ref()
        ],
        bump
    )]
    pub vault: Account<'info, VaultState>,
    pub system_program: Program<'info, System>,
}
pub fn handler(ctx:Context<Initialize>)->Result<()>{
      let vault  = &mut ctx.accounts.vault;
      vault.authority = ctx.accounts.authority.key();
      vault.mint = PublicKey::default();
      vault.vault_ata = PublicKey::default();
      vault.bump = ctx.bumps.vault;

      Ok(())
}