use anchor_lang::prelude::*;

use crate::{Vault, VAULT_SEED};

#[derive(Accounts)]
pub struct Close<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [VAULT_SEED.as_bytes(), owner.key().as_ref()],
        bump = vault_pda.bump,
        close = owner,
    )]
    pub vault_pda: Account<'info, Vault>,
}

pub fn handler(_ctx: Context<Close>) -> Result<()> {
    Ok(())
}
