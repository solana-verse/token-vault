use anchor_lang::prelude::*;

use crate::{constants::*, state::VaultDataAccount};

#[derive(Accounts)]
pub struct Initialize<'info> {
}

pub fn handle_initialize(ctx: Context<Initialize>) -> Result<()> {
    Ok(())
}
