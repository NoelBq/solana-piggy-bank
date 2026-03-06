use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct PiggyBank {
    pub owner: Pubkey,
    pub goal_amount: u64,
    pub saved_amount: u64,
    pub unlock_timestamp: i64,
    pub bump: u8,
}
