use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::errors::PiggyBankError;
use crate::state::PiggyBank;

#[derive(Accounts)]
pub struct Withdraw<'info> {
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

pub fn handler(ctx: Context<Withdraw>) -> Result<()> {
    let piggy_bank = &ctx.accounts.piggy_bank;
    let clock = Clock::get()?;

    let goal_reached = piggy_bank.saved_amount >= piggy_bank.goal_amount;
    let time_passed = clock.unix_timestamp >= piggy_bank.unlock_timestamp;

    require!(
        goal_reached || time_passed,
        PiggyBankError::WithdrawConditionsNotMet
    );

    let amount = piggy_bank.saved_amount;
    if amount == 0 {
        return Ok(());
    }

    let user_key = ctx.accounts.user.key();
    let vault_bump = ctx.bumps.vault;
    let signer_seeds: &[&[&[u8]]] = &[&[b"vault", user_key.as_ref(), &[vault_bump]]];

    system_program::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.user.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
    )?;

    let piggy_bank = &mut ctx.accounts.piggy_bank;
    piggy_bank.saved_amount = 0;

    Ok(())
}
