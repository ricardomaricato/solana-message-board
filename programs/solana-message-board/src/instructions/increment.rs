use anchor_lang::prelude::*;

use crate::{
    constants::{BOARD_SEED, MAX_MESSAGE_LEN, MESSAGE_SEED},
    error::ErrorCode,
    state::{Board, Message},
};

#[derive(Accounts)]
#[instruction(content: String)]
pub struct PostMessage<'info> {
    #[account(mut)]
    pub author: Signer<'info>,
    #[account(
        mut,
        seeds = [BOARD_SEED, board.authority.as_ref()],
        bump = board.bump
    )]
    pub board: Account<'info, Board>,
    #[account(
        init,
        payer = author,
        space = Message::INIT_SPACE,
        seeds = [MESSAGE_SEED, board.key().as_ref(), &board.message_count.to_le_bytes()],
        bump
    )]
    pub message: Account<'info, Message>,
    pub system_program: Program<'info, System>,
}

pub fn handle_post_message(ctx: Context<PostMessage>, content: String) -> Result<()> {
    require!(!content.is_empty(), ErrorCode::MessageEmpty);
    require!(content.len() <= MAX_MESSAGE_LEN, ErrorCode::MessageTooLong);

    let board = &mut ctx.accounts.board;
    let message = &mut ctx.accounts.message;

    message.author = ctx.accounts.author.key();
    message.board = board.key();
    message.index = board.message_count;
    message.content = content.clone();
    message.timestamp = Clock::get()?.unix_timestamp;
    message.bump = ctx.bumps.message;

    board.message_count += 1;

    msg!(
        "Message #{} posted by {}: {}",
        message.index,
        message.author,
        content
    );
    Ok(())
}
