use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Only the vault authority can update this vault")]
    Unauthorized,
}
