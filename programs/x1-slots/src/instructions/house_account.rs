use anchor_lang::prelude::*;

use crate::state::house::House;
use crate::error::GameError;

use crate::HOUSE;

pub fn initialize_house_handler(ctx: Context<InitializeHouse>) -> Result<()> {
    ctx.accounts.house.owner = ctx.accounts.payer.key();
    Ok(())
}

pub fn withdraw_house_handler(ctx: Context<WithdrawHouse>, amount: u64) -> Result<()> {
    require_keys_eq!(ctx.accounts.house.owner, ctx.accounts.payer.key(), GameError::NotAnOwner);

    **ctx.accounts.house.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.payer.to_account_info().try_borrow_mut_lamports()? += amount;

    Ok(())
}

#[derive(Accounts)]
pub struct InitializeHouse<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init_if_needed,
        payer = payer,
        space =  House::INIT_SPACE + 8,
        seeds = [HOUSE], 
        bump
    )]
    pub house: Account<'info, House>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct WithdrawHouse<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [HOUSE], 
        bump
    )]
    pub house: Account<'info, House>,
    pub system_program: Program<'info, System>,
}



