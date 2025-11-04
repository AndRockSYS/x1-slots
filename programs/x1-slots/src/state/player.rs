use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Player {
    pub owner: Pubkey,
    pub balance: u64,
    pub last_bet: u64,
    pub last_seed: [u8; 32],
}
