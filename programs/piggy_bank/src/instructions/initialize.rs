use anchor_lang::prelude::*;
use crate::errors::PiggyBankError;
use crate::state::PiggyBank;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,
        payer = user,
        space = 8 + PiggyBank::INIT_SPACE,
        seeds = [b"piggy", user.key().as_ref()],
        bump,
    )]
    pub piggy_bank: Account<'info, PiggyBank>,

    /// CHECK: Vault PDA that holds SOL. Initialized as a system-owned account.
    #[account(
        mut,
        seeds = [b"vault", user.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Initialize>, goal_amount: u64, unlock_timestamp: i64) -> Result<()> {
    require!(goal_amount > 0, PiggyBankError::InvalidGoalAmount);

    let clock = Clock::get()?;
    require!(
        unlock_timestamp > clock.unix_timestamp,
        PiggyBankError::InvalidUnlockTimestamp
    );

    let piggy_bank = &mut ctx.accounts.piggy_bank;
    piggy_bank.owner = ctx.accounts.user.key();
    piggy_bank.goal_amount = goal_amount;
    piggy_bank.saved_amount = 0;
    piggy_bank.unlock_timestamp = unlock_timestamp;
    piggy_bank.bump = ctx.bumps.piggy_bank;

    Ok(())
}
