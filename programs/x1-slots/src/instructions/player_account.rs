use anchor_lang::prelude::*;

use crate::state::player::Player;
use crate::event::{InitializePlayerEvent, DepositEvent, WithdrawEvent};

use crate::PLAYER;

pub fn initialize_player_handler(ctx: Context<InitializePlayer>) -> Result<()> {
    ctx.accounts.player.owner = ctx.accounts.payer.key();
    emit!(InitializePlayerEvent {
        owner: ctx.accounts.player.owner,
        player: ctx.accounts.player.key()
    });

    Ok(())
}

pub fn deposit_handler(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let player = &mut ctx.accounts.player;

    **ctx.accounts.payer.to_account_info().try_borrow_mut_lamports()? -= amount;
    **player.to_account_info().try_borrow_mut_lamports()? += amount;

    player.balance += amount;

    emit!(DepositEvent {
        player: ctx.accounts.player.key(),
        amount
    });

    Ok(())
}

pub fn withdraw_handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let player = &mut ctx.accounts.player;

    **player.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.payer.to_account_info().try_borrow_mut_lamports()? += amount;

    player.balance -= amount;

    emit!(WithdrawEvent {
        player: ctx.accounts.player.key(),
        amount
    });

    Ok(())
}

#[derive(Accounts)]
pub struct InitializePlayer<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init_if_needed,
        payer = payer,
        space =  Player::INIT_SPACE + 8,
        seeds = [PLAYER, payer.key().to_bytes().as_slice()], 
        bump
    )]
    pub player: Account<'info, Player>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [PLAYER, payer.key().to_bytes().as_slice()], 
        bump
    )]
    pub player: Account<'info, Player>,
    pub system_program: Program<'info, System>,
}


#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [PLAYER, payer.key().to_bytes().as_slice()], 
        bump
    )]
    pub player: Account<'info, Player>,
    pub system_program: Program<'info, System>,
}



