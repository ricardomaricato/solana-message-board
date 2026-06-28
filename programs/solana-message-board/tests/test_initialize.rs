use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

fn program_bytes() -> &'static [u8] {
    include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/solana_message_board.so"
    ))
}

fn setup_svm(payer: &Keypair) -> (LiteSVM, Pubkey) {
    let program_id = solana_message_board::id();
    let mut svm = LiteSVM::new();
    svm.add_program(program_id, program_bytes()).unwrap();
    svm.airdrop(&payer.pubkey(), 10_000_000_000).unwrap();
    (svm, program_id)
}

fn board_pda(authority: &Pubkey, program_id: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(
        &[solana_message_board::constants::BOARD_SEED, authority.as_ref()],
        program_id,
    )
    .0
}

fn message_pda(board: &Pubkey, index: u64, program_id: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(
        &[
            solana_message_board::constants::MESSAGE_SEED,
            board.as_ref(),
            &index.to_le_bytes(),
        ],
        program_id,
    )
    .0
}

fn send_ix(
    svm: &mut LiteSVM,
    ix: Instruction,
    payer: &Keypair,
) -> litesvm::types::TransactionResult {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer]).unwrap();
    svm.send_transaction(tx)
}

#[test]
fn test_initialize_board() {
    let authority = Keypair::new();
    let (mut svm, program_id) = setup_svm(&authority);
    let board = board_pda(&authority.pubkey(), &program_id);

    let ix = Instruction::new_with_bytes(
        program_id,
        &solana_message_board::instruction::InitializeBoard {}.data(),
        solana_message_board::accounts::InitializeBoard {
            authority: authority.pubkey(),
            board,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let res = send_ix(&mut svm, ix, &authority);
    assert!(res.is_ok(), "initialize_board failed: {:?}", res.err());

    let board_account = svm.get_account(&board).unwrap();
    let mut data: &[u8] = &board_account.data;
    let board_state = solana_message_board::state::Board::try_deserialize(&mut data).unwrap();
    assert_eq!(board_state.authority, authority.pubkey());
    assert_eq!(board_state.message_count, 0);
}

#[test]
fn test_post_message() {
    let authority = Keypair::new();
    let (mut svm, program_id) = setup_svm(&authority);
    let board = board_pda(&authority.pubkey(), &program_id);

    let init_ix = Instruction::new_with_bytes(
        program_id,
        &solana_message_board::instruction::InitializeBoard {}.data(),
        solana_message_board::accounts::InitializeBoard {
            authority: authority.pubkey(),
            board,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );
    send_ix(&mut svm, init_ix, &authority).unwrap();

    let content = "Hello, Solana!".to_string();
    let message_0 = message_pda(&board, 0, &program_id);

    let post_ix = Instruction::new_with_bytes(
        program_id,
        &solana_message_board::instruction::PostMessage {
            content: content.clone(),
        }
        .data(),
        solana_message_board::accounts::PostMessage {
            author: authority.pubkey(),
            board,
            message: message_0,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let res = send_ix(&mut svm, post_ix, &authority);
    assert!(res.is_ok(), "post_message failed: {:?}", res.err());

    let msg_account = svm.get_account(&message_0).unwrap();
    let mut data: &[u8] = &msg_account.data;
    let msg_state = solana_message_board::state::Message::try_deserialize(&mut data).unwrap();
    assert_eq!(msg_state.content, content);
    assert_eq!(msg_state.author, authority.pubkey());
    assert_eq!(msg_state.index, 0);

    let board_account = svm.get_account(&board).unwrap();
    let mut data: &[u8] = &board_account.data;
    let board_state = solana_message_board::state::Board::try_deserialize(&mut data).unwrap();
    assert_eq!(board_state.message_count, 1);
}

#[test]
fn test_post_multiple_messages() {
    let authority = Keypair::new();
    let (mut svm, program_id) = setup_svm(&authority);
    let board = board_pda(&authority.pubkey(), &program_id);

    let init_ix = Instruction::new_with_bytes(
        program_id,
        &solana_message_board::instruction::InitializeBoard {}.data(),
        solana_message_board::accounts::InitializeBoard {
            authority: authority.pubkey(),
            board,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );
    send_ix(&mut svm, init_ix, &authority).unwrap();

    for i in 0u64..3 {
        let msg_pda = message_pda(&board, i, &program_id);
        let content = format!("Message #{i}");
        let post_ix = Instruction::new_with_bytes(
            program_id,
            &solana_message_board::instruction::PostMessage {
                content: content.clone(),
            }
            .data(),
            solana_message_board::accounts::PostMessage {
                author: authority.pubkey(),
                board,
                message: msg_pda,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        );
        let res = send_ix(&mut svm, post_ix, &authority);
        assert!(res.is_ok(), "post_message #{i} failed: {:?}", res.err());
    }

    let board_account = svm.get_account(&board).unwrap();
    let mut data: &[u8] = &board_account.data;
    let board_state = solana_message_board::state::Board::try_deserialize(&mut data).unwrap();
    assert_eq!(board_state.message_count, 3);
}
