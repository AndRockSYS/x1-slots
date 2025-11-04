use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct House {
    pub owner: Pubkey,
    pub balance: u64,
}
