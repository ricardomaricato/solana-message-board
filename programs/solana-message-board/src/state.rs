use anchor_lang::prelude::*;

use crate::constants::MAX_MESSAGE_LEN;

#[account]
pub struct Board {
    pub authority: Pubkey,
    pub message_count: u64,
    pub bump: u8,
}

impl Board {
    pub const INIT_SPACE: usize = 8 + 32 + 8 + 1;
}

#[account]
pub struct Message {
    pub author: Pubkey,
    pub board: Pubkey,
    pub index: u64,
    pub content: String,
    pub timestamp: i64,
    pub bump: u8,
}

impl Message {
    pub const INIT_SPACE: usize = 8 + 32 + 32 + 8 + (4 + MAX_MESSAGE_LEN) + 8 + 1;
}
