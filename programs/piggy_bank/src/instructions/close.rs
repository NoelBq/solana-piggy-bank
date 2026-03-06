use anchor_lang::prelude::*;
use crate::errors::PiggyBankError;
use crate::state::PiggyBank;

#[derive(Accounts)]
pub struct Close<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [b"piggy", user.key().as_ref()],
        bump = piggy_bank.bump,
        constraint = piggy_bank.owner == user.key() @ PiggyBankError::Unauthorized,
        close = user,
    )]
    pub piggy_bank: Account<'info, PiggyBank>,
}

pub fn handler(ctx: Context<Close>) -> Result<()> {
    require!(
        ctx.accounts.piggy_bank.saved_amount == 0,
        PiggyBankError::PiggyBankNotEmpty
    );

    Ok(())
}
