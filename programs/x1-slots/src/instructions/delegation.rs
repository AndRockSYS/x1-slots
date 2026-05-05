use anchor_lang::prelude::*;

use ephemeral_rollups_sdk::anchor::{commit, delegate};
use ephemeral_rollups_sdk::cpi::DelegateConfig;
use ephemeral_rollups_sdk::ephem::commit_and_undelegate_accounts;

use crate::state::player::Player;

use crate::PLAYER;

pub fn delegate_handler(ctx: Context<DelegateInput>) -> Result<()> {
    ctx.accounts.delegate_player(
        &ctx.accounts.payer,
        &[PLAYER, ctx.accounts.payer.key().as_ref()],
        DelegateConfig { 
            validator: ctx.remaining_accounts.first().map(|acc| acc.key()),
            commit_frequency_ms: 30_000, 
            ..Default::default()
        }
    )?;
    Ok(())
}

pub fn undelegate_handler(ctx: Context<Undelegate>) -> Result<()> {
    commit_and_undelegate_accounts(
        &ctx.accounts.payer,
        vec![&ctx.accounts.player.to_account_info()],
        &ctx.accounts.magic_context,
        &ctx.accounts.magic_program,
    )?;
    Ok(())
}

#[delegate]
#[derive(Accounts)]
pub struct DelegateInput<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK PDA to delegate
    #[account(
        mut,
        del,
        seeds = [PLAYER, payer.key().to_bytes().as_slice()],
        bump
    )]
    pub player: Account<'info, Player>,
}

#[commit]
#[derive(Accounts)]
pub struct Undelegate<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut, 
        seeds = [PLAYER, payer.key().to_bytes().as_slice()], 
        bump
    )]
    pub player: Account<'info, Player>,
}
