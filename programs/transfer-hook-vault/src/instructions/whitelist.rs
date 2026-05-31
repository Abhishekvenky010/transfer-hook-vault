use anchor_lang::prelude::*;

use crate::{
    constant::*,
    state::*,
};

#[derive(Accounts)]
pub struct AddToWhitelist<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    pub user: UncheckedAccount<'info>,

    #[account(
        init,
        payer = authority,
        space = WhitelistEntry::LEN,
        seeds = [
            WHITELIST_SEED,
            user.key().as_ref()
        ],
        bump
    )]
    pub whitelist: Account<'info, WhitelistEntry>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RemoveFromWhitelist<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    pub user: UncheckedAccount<'info>,

    #[account(
        mut,
        close = authority,
        seeds = [
            WHITELIST_SEED,
            user.key().as_ref()
        ],
        bump = whitelist.bump
    )]
    pub whitelist: Account<'info, WhitelistEntry>,
}

pub fn add_handler(
    ctx: Context<AddToWhitelist>,
    allowed_amount: u64,
) -> Result<()> {
    let whitelist = &mut ctx.accounts.whitelist;

    whitelist.user = ctx.accounts.user.key();
    whitelist.allowed_amount = allowed_amount;
    whitelist.bump = ctx.bumps.whitelist;

    Ok(())
}

pub fn remove_handler(
    _ctx: Context<RemoveFromWhitelist>,
) -> Result<()> {
    Ok(())
}