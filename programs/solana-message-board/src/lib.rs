pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("GmaHPyiYeN5YD5gkHvgW7WiJZHMuWExWM9TjeGERvgov");

#[program]
pub mod solana_message_board {
    use super::*;

    pub fn initialize_board(ctx: Context<InitializeBoard>) -> Result<()> {
        crate::instructions::initialize::handle_initialize_board(ctx)
    }

    pub fn post_message(ctx: Context<PostMessage>, content: String) -> Result<()> {
        crate::instructions::increment::handle_post_message(ctx, content)
    }
}
