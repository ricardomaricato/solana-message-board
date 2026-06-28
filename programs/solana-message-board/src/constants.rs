use anchor_lang::prelude::*;

#[constant]
pub const BOARD_SEED: &[u8] = b"board";

#[constant]
pub const MESSAGE_SEED: &[u8] = b"message";

pub const MAX_MESSAGE_LEN: usize = 280;
