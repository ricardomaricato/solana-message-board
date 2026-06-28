use anchor_lang::prelude::*;

use crate::{constants::BOARD_SEED, state::Board};

#[derive(Accounts)]
pub struct InitializeBoard<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = Board::INIT_SPACE,
        seeds = [BOARD_SEED, authority.key().as_ref()],
        bump
    )]
    pub board: Account<'info, Board>,
    pub system_program: Program<'info, System>,
}

pub fn handle_initialize_board(ctx: Context<InitializeBoard>) -> Result<()> {
    let board = &mut ctx.accounts.board;
    board.authority = ctx.accounts.authority.key();
    board.message_count = 0;
    board.bump = ctx.bumps.board;
    msg!("Board initialized for authority {}", board.authority);
    Ok(())
}
