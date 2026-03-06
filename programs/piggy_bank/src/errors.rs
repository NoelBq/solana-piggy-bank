use anchor_lang::prelude::*;

#[error_code]
pub enum PiggyBankError {
    #[msg("Goal amount must be greater than zero")]
    InvalidGoalAmount,

    #[msg("Unlock timestamp must be in the future")]
    InvalidUnlockTimestamp,

    #[msg("Deposit amount must be greater than zero")]
    InvalidDepositAmount,

    #[msg("Arithmetic overflow")]
    Overflow,

    #[msg("Withdrawal conditions not met: goal not reached and unlock time not passed")]
    WithdrawConditionsNotMet,

    #[msg("Piggy bank still has funds; withdraw before closing")]
    PiggyBankNotEmpty,

    #[msg("Only the piggy bank owner can perform this action")]
    Unauthorized,
}
