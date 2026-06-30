use anchor_lang::prelude::*;

use crate::{error::VaultError, Vault, VAULT_SEED};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [VAULT_SEED.as_bytes(), owner.key().as_ref()],
        bump = vault_pda.bump,
    )]
    pub vault_pda: Account<'info, Vault>,
}

pub fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let rent = Rent::get()?.minimum_balance(8 + Vault::INIT_SPACE);
    let max_withdrawable = ctx
        .accounts
        .vault_pda
        .get_lamports()
        .checked_sub(rent)
        .ok_or(VaultError::InsufficientFunds)?;
    require!(amount <= max_withdrawable, VaultError::InsufficientFunds);

    // withdraw all if amount is 0
    let amount = if amount == 0 {
        max_withdrawable
    } else {
        amount
    };
    require!(amount > 0, VaultError::InsufficientFunds);

    ctx.accounts.vault_pda.sub_lamports(amount)?;
    ctx.accounts.owner.add_lamports(amount)?;
    Ok(())
}
