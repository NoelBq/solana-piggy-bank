use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::errors::PiggyBankError;
use crate::state::PiggyBank;

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [b"piggy", user.key().as_ref()],
        bump = piggy_bank.bump,
        constraint = piggy_bank.owner == user.key() @ PiggyBankError::Unauthorized,
    )]
    pub piggy_bank: Account<'info, PiggyBank>,

    /// CHECK: Vault PDA that holds SOL.
    #[account(
        mut,
        seeds = [b"vault", user.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    require!(amount > 0, PiggyBankError::InvalidDepositAmount);

    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.user.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        ),
        amount,
    )?;

    let piggy_bank = &mut ctx.accounts.piggy_bank;
    piggy_bank.saved_amount = piggy_bank
        .saved_amount
        .checked_add(amount)
        .ok_or(PiggyBankError::Overflow)?;

    Ok(())
}
