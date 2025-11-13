use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::ephemeral;

mod error;
mod event;
mod helpers;
mod instructions;
mod state;

use instructions::*;

declare_id!("GyzwBDUrDKFd14W86CUaKystXx4cxiT78ai1txP3SUFJ");

pub const PLAYER: &[u8] = b"x1_slots_player";
pub const HOUSE: &[u8] = b"x1_slots_house";

pub const COMMISSION: u64 = 800;

#[ephemeral]
#[program]
pub mod x1_slots {
    use super::*;

    pub fn initialize_house(ctx: Context<InitializeHouse>) -> Result<()> {
        initialize_house_handler(ctx)
    }

    pub fn withdraw_house(ctx: Context<WithdrawHouse>, amount: u64) -> Result<()> {
        withdraw_house_handler(ctx, amount)
    }

    pub fn initialize_player(ctx: Context<InitializePlayer>) -> Result<()> {
        initialize_player_handler(ctx)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        deposit_handler(ctx, amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        withdraw_handler(ctx, amount)
    }

    pub fn delegate(ctx: Context<DelegateInput>) -> Result<()> {
        delegate_handler(ctx)
    }

    pub fn undelegate(ctx: Context<Undelegate>) -> Result<()> {
        undelegate_handler(ctx)
    }

    pub fn spin_delegated(ctx: Context<SpinDelegate>, bet: u64, client_seed: u8) -> Result<()> {
        spin_delegate_handler(ctx, bet, client_seed)
    }

    pub fn callback_spin(_ctx: Context<CallbackSpin>, randomness: [u8; 32]) -> Result<()> {
        callback_spin_handler(_ctx, randomness)
    }
}
