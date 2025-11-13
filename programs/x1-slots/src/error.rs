use anchor_lang::prelude::*;

#[error_code]
pub enum GameError {
    #[msg("Player balance is low")]
    LowBalance,
    #[msg("Not an owner")]
    NotAnOwner,
    #[msg("Invalid bet decode")]
    InvalidCallbackArgs,
}
