use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct VaultDataAccount {
    pub amount: u64,
    pub token_mint: Pubkey,
    pub bump: u8,
    pub authority: Pubkey,
}
