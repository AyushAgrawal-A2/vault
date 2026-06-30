use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{Vault, VAULT_SEED};

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub owner: SystemAccount<'info>,
    #[account(
        mut,
        seeds = [VAULT_SEED.as_bytes(), owner.key().as_ref()],
        bump = vault_pda.bump,
    )]
    pub vault_pda: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    transfer(
        CpiContext::new(
            ctx.accounts.system_program.key(),
            Transfer {
                from: ctx.accounts.payer.to_account_info(),
                to: ctx.accounts.vault_pda.to_account_info(),
            },
        ),
        amount,
    )?;
    Ok(())
}
