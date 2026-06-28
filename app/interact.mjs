import { readFileSync } from 'fs';
import { homedir } from 'os';
import { join } from 'path';
import * as anchor from '@coral-xyz/anchor';
import { PublicKey, Connection, Keypair } from '@solana/web3.js';

const PROGRAM_ID = new PublicKey('GmaHPyiYeN5YD5gkHvgW7WiJZHMuWExWM9TjeGERvgov');
const HELIUS_RPC = 'https://devnet.helius-rpc.com/?api-key=ae0c317c-a0ce-4da9-ac4b-979ac27f9abe';
const BOARD_SEED = Buffer.from('board');
const MESSAGE_SEED = Buffer.from('message');
const EXPLORER = 'https://explorer.solana.com';

function loadKeypair(path) {
  const resolved = path.startsWith('~') ? join(homedir(), path.slice(1)) : path;
  return Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(resolved, 'utf8'))));
}

function boardPda(authority) {
  return PublicKey.findProgramAddressSync([BOARD_SEED, authority.toBuffer()], PROGRAM_ID)[0];
}

function messagePda(board, index) {
  const buf = Buffer.alloc(8);
  buf.writeBigUInt64LE(BigInt(index));
  return PublicKey.findProgramAddressSync([MESSAGE_SEED, board.toBuffer(), buf], PROGRAM_ID)[0];
}

async function main() {
  const keypair = loadKeypair('~/workspaces/ws-personal/wallet.json');
  const connection = new Connection(HELIUS_RPC, 'confirmed');
  const provider = new anchor.AnchorProvider(connection, new anchor.Wallet(keypair), { commitment: 'confirmed' });
  anchor.setProvider(provider);

  const idl = JSON.parse(readFileSync(new URL('../target/idl/solana_message_board.json', import.meta.url), 'utf8'));
  const program = new anchor.Program(idl, provider);

  const board = boardPda(keypair.publicKey);

  console.log(`wallet  : ${keypair.publicKey.toBase58()}`);
  console.log(`board   : ${board.toBase58()}`);
  console.log(`program : ${PROGRAM_ID.toBase58()}`);

  const boardInfo = await connection.getAccountInfo(board);
  if (!boardInfo) {
    console.log('\n[1/2] initialize_board...');
    const sig = await program.methods
      .initializeBoard()
      .accounts({ authority: keypair.publicKey, board })
      .rpc();
    console.log(`sig     : ${sig}`);
    console.log(`explorer: ${EXPLORER}/tx/${sig}?cluster=devnet`);
  } else {
    console.log('\n[1/2] board already exists — skipping initialize_board');
  }

  const boardState = await program.account.board.fetch(board);
  const index = Number(boardState.messageCount);
  const message = messagePda(board, index);

  console.log(`\n[2/2] post_message (index=${index})...`);
  const content = 'Hello from solana-message-board! Built with solana-ai-kit v2.1.0 + safe-ai-skill v1.0.0.';
  const sig2 = await program.methods
    .postMessage(content)
    .accounts({ author: keypair.publicKey, board, message })
    .rpc();
  console.log(`sig     : ${sig2}`);
  console.log(`explorer: ${EXPLORER}/tx/${sig2}?cluster=devnet`);

  const msgState = await program.account.message.fetch(message);
  console.log(`\nverified:`);
  console.log(`  content  : "${msgState.content}"`);
  console.log(`  author   : ${msgState.author.toBase58()}`);
  console.log(`  index    : ${msgState.index}`);
  console.log(`  timestamp: ${msgState.timestamp}`);
}

main().catch(err => { console.error(err); process.exit(1); });
