# solana-message-board

An Anchor program on Solana devnet that lets anyone create a message board and post messages on-chain.

Built for **Challenge 2** using [solana-ai-kit v2.1.0](https://github.com/solanabr/solana-ai-kit) and [safe-ai-skill v1.0.0](https://github.com/solanabr/safe-ai-skill) installed locally inside the repo.

## Program

| | |
|---|---|
| Program ID | `GmaHPyiYeN5YD5gkHvgW7WiJZHMuWExWM9TjeGERvgov` |
| Network | Solana Devnet |
| Deploy tx | [4Uz23GX...](https://explorer.solana.com/tx/4Uz23GXVHNhaixvdzPkyxgEVRrq74rXLRS3UqPK3uz9sd9G7pf7qq2Z6vSbTAYgcCmArgBKbJbcnxiWBfQxb9Rd5?cluster=devnet) |
| initialize_board tx | [4V7vca8...](https://explorer.solana.com/tx/4V7vca8ems1h5AVV39uBgM1WLbbnpPQBYa83DACZTSQQ2mUq7KYcDtCJ19UCfY85njpUJgwgmYXgwXBpGqVe6AHE?cluster=devnet) |
| post_message tx | [sVjwpF6...](https://explorer.solana.com/tx/sVjwpF6VUp9HoCJ9RvG9DMpsC9aUHrEQaxH1hHaJEqDcBgmv9njVHEdSQBTabQiAiDWbqsfan7zrRTmY3xGNR1L?cluster=devnet) |

## Instructions

### `initialize_board`
Creates a `Board` PDA (seeds: `["board", authority]`) owned by the caller.

| Account | Role |
|---------|------|
| `authority` | Signer + payer; becomes board owner |
| `board` | PDA initialized |
| `system_program` | Required for account creation |

### `post_message`
Appends a `Message` PDA (seeds: `["message", board, message_count]`) to the board.

| Account | Role |
|---------|------|
| `author` | Signer + payer |
| `board` | Board PDA (mutable; message_count incremented) |
| `message` | New message PDA initialized |
| `system_program` | Required for account creation |

| Arg | Type | Notes |
|-----|------|-------|
| `content` | `String` | 1–280 characters |

## Accounts

```
Board {
  authority:     Pubkey,   // board owner
  message_count: u64,      // total messages posted
  bump:          u8,
}

Message {
  author:    Pubkey,
  board:     Pubkey,
  index:     u64,
  content:   String,       // max 280 chars
  timestamp: i64,          // unix timestamp (Clock::get())
  bump:      u8,
}
```

## Build & Test

```bash
# build
anchor build

# tests (LiteSVM — no validator needed)
cargo test

# expected output
test test_initialize_board ... ok
test test_post_message ... ok
test test_post_multiple_messages ... ok
```

## Deploy

Requires ~1.131 SOL for the 159 KB binary. Get devnet SOL at:
- https://faucet.quicknode.com/solana/devnet
- https://faucet.solana.com

```bash
HELIUS_URL="https://devnet.helius-rpc.com/?api-key=<YOUR_KEY>"

solana program deploy \
  target/deploy/solana_message_board.so \
  --url "$HELIUS_URL" \
  --keypair ~/workspaces/ws-personal/wallet.json \
  --program-id target/deploy/solana_message_board-keypair.json \
  --use-rpc \
  --max-sign-attempts 50
```

## Interact

```bash
cd app
npm install
NODE_TLS_REJECT_UNAUTHORIZED=0 node interact.mjs
```

`NODE_TLS_REJECT_UNAUTHORIZED=0` is required on macOS 26 (Darwin 25+) due to a `rustls`/TLS incompatibility with the default Solana RPC client.

## Skills installed locally

Both skills are scoped to this repo only (`.claude/` directory) and are not installed globally.

### solana-ai-kit v2.1.0

```bash
SOLANA_AI_KIT_LOCAL_SRC=/tmp/solana-ai-kit bash install.sh solana-message-board
```

Installs Claude Code agents, skills, rules, commands, and binaries into `.claude/`.

### safe-ai-skill v1.0.0

Security firewall plugin with hooks for:
- `gate-bash` — gates `solana *`, `anchor *`, `spl-token *` commands
- `gate-bash-secrets` — redacts secrets from bash output
- `gate-read` — blocks reads of sensitive paths
- `gate-mcp` — validates MCP tool calls
- `prompt-guard` — injection detection

Plugin is at `.claude/plugins/safe-ai-skill/`.

## Project structure

```
solana-message-board/
├── .claude/                    # solana-ai-kit + safe-ai-skill (local only)
│   ├── plugins/safe-ai-skill/
│   ├── agents/
│   ├── skills/
│   └── ...
├── programs/solana-message-board/
│   └── src/
│       ├── lib.rs
│       ├── constants.rs
│       ├── state.rs
│       ├── error.rs
│       └── instructions/
│           ├── initialize.rs   # initialize_board
│           └── increment.rs    # post_message
├── app/
│   ├── package.json
│   └── interact.mjs            # Node.js interaction script
├── Anchor.toml
└── Cargo.toml
```
