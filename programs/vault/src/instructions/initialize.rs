use anchor_lang::prelude::*;

use crate::{Vault, VAULT_SEED};

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub owner: SystemAccount<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + Vault::INIT_SPACE,
        seeds = [VAULT_SEED.as_bytes(), owner.key().as_ref()],
        bump,
    )]
    pub vault_pda: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Initialize>) -> Result<()> {
    ctx.accounts.vault_pda.bump = ctx.bumps.vault_pda;
    Ok(())
}
