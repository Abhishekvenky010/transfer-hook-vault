use anchor_lang::prelude::*;

pub mod constant;
pub mod instructions;
pub mod error;
pub mod state;
declare_id!("AmtiKUWudRFNBwi8NaymELfLKzwWedGw1nm3c9x7wURa");
#[program]
pub mod transfer_hook_vault{

     use super::*;

    pub fn initialize(ctx: Context<Initialize>,)->Result<()>{
        instructions::initialize::handler(ctx)
    }

    pub fn add_to_whiteList(ctx: Context<AddToWhiteList>, allowed_amount:u64,)->Result<()>{
        instructions::whitelist::add_handler(ctx,allowed_amount)
    }
    pub fn remove_from_whiteList(ctx:Context<RemoveFromWhiteList>)->Result<()>{
        instructions::whitelist::remove_handler(ctx)
    }
     pub fn deposit(
        ctx: Context<Deposit>,
        amount: u64,
    ) -> Result<()> {
        instructions::deposit::handler(ctx, amount)
    }

    pub fn withdraw(
        ctx: Context<Withdraw>,
        amount: u64,
    ) -> Result<()> {
        instructions::withdraw::handler(ctx, amount)
    }

    pub fn execute(
        ctx: Context<Execute>,
        amount: u64,
    ) -> Result<()> {
        instructions::execute::handler(ctx, amount)
    }
}
