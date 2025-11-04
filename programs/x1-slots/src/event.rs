use anchor_lang::prelude::*;

#[event]
pub struct InitializePlayerEvent {
    pub owner: Pubkey,
    pub player: Pubkey,
}

#[event]
pub struct DepositEvent {
    pub player: Pubkey,
    pub amount: u64,
}

#[event]
pub struct WithdrawEvent {
    pub player: Pubkey,
    pub amount: u64,
}

#[event]
pub struct RequestRandomnessEvent {
    pub player: Pubkey,
    pub seed: u8,
}

#[event]
pub struct SpinResultEvent {
    pub player: Pubkey,
    pub result: [u8; 32],
}
