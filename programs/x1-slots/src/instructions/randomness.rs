use anchor_lang::prelude::*;

use ephemeral_vrf_sdk::anchor::vrf;
use ephemeral_vrf_sdk::instructions::{create_request_randomness_ix, RequestRandomnessParams};

use crate::instruction;

use crate::state::house::House;
use crate::state::player::Player;
use crate::state::spin_sign::SpinSign;

use crate::error::GameError;
use crate::event::{RequestRandomnessEvent, SpinResultEvent};
use crate::helpers::spin::{calculate_outcome, number_to_sign};

use crate::{PLAYER, HOUSE, COMMISSION};
use crate::ID;

pub fn spin_delegate_handler(
    ctx: Context<SpinDelegate>, 
    bet: u64,
    client_seed: u8
) -> Result<()> {
    require!(ctx.accounts.player.balance >= bet, GameError::LowBalance);

    let ix = create_request_randomness_ix(RequestRandomnessParams {
        payer: ctx.accounts.payer.key(),
        oracle_queue: ctx.accounts.oracle_queue.key(),
        callback_program_id: ID,
        callback_discriminator: instruction::CallbackSpin::DISCRIMINATOR.to_vec(),
        caller_seed: [client_seed; 32],
        accounts_metas: None,
        ..Default::default()
    });
    ctx.accounts
        .invoke_signed_vrf(&ctx.accounts.payer.to_account_info(), &ix)?;

    let player = &mut ctx.accounts.player;

    player.balance -= bet;
    player.last_bet = bet;

    emit!(RequestRandomnessEvent {
        player: player.key(),
        seed: client_seed
    });

    Ok(())
}

pub fn callback_spin_handler(
    ctx: Context<CallbackSpin>, 
    mut randomness: [u8; 32]
) -> Result<()> {
    let mut results: [SpinSign; 5] = [SpinSign::Bar; 5];

    *&mut ctx.accounts.player.last_seed = randomness;

    for i in 0..5 {
        let rnd = ephemeral_vrf_sdk::rnd::random_u32(&randomness);
        let converted = (rnd % 10001) as u16;

        results[i] = number_to_sign(converted);

        for j in 0..32 {
            randomness[j] ^= ((rnd >> (j % 32)) as u8).wrapping_add(j as u8);
        }
    }

    let player = &mut ctx.accounts.player;
    let house = &mut ctx.accounts.house;

    let commission = player.last_bet * COMMISSION / 10_000;
    let user_bet = player.last_bet - commission;
    let reward = calculate_outcome(user_bet, results);

    **player.to_account_info().try_borrow_mut_lamports()? -= commission;
    **house.to_account_info().try_borrow_mut_lamports()? += commission;

    **house.to_account_info().try_borrow_mut_lamports()? -= reward - user_bet;
    **player.to_account_info().try_borrow_mut_lamports()? += reward - user_bet;

    player.balance += reward - user_bet;
    player.last_seed = randomness;

    emit!(SpinResultEvent {
        player: player.key(),
        result: randomness
    });

    Ok(())
}

#[vrf]
#[derive(Accounts)]
pub struct SpinDelegate<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        seeds = [PLAYER, payer.key().to_bytes().as_slice()], 
        bump
    )]
    pub player: Account<'info, Player>,
    /// CHECK: The oracle queue
    #[account(
        mut,
        address = ephemeral_vrf_sdk::consts::DEFAULT_EPHEMERAL_QUEUE
    )]
    pub oracle_queue: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct CallbackSpin<'info> {
    #[account(address = ephemeral_vrf_sdk::consts::VRF_PROGRAM_IDENTITY)]
    pub vrf_program_identity: Signer<'info>,
    #[account(
        mut,
        seeds = [HOUSE], 
        bump
    )]
    pub house: Account<'info, House>,
    #[account(mut)]
    pub player: Account<'info, Player>,
}
