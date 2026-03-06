use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("E8VUk3V2fH5g5xdj6FR1wC3fEeLpFv6airSwBEigzW6c");

#[program]
pub mod piggy_bank {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        goal_amount: u64,
        unlock_timestamp: i64,
    ) -> Result<()> {
        instructions::initialize::handler(ctx, goal_amount, unlock_timestamp)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit::handler(ctx, amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        instructions::withdraw::handler(ctx)
    }

    pub fn close(ctx: Context<Close>) -> Result<()> {
        instructions::close::handler(ctx)
    }
}
