# Tipzy 💸

**A Social Tipping Protocol for Blockchain Adoption**

Tipzy is a revolutionary social tipping platform built on Solana that enables frictionless cryptocurrency tipping through social media platforms like Telegram. By creating secure vaults for sender-recipient pairs, Tipzy allows users to send and receive SOL and SPL tokens without requiring recipients to have existing wallets, dramatically lowering the barrier to blockchain adoption.

## Table of Contents

- [Overview](#overview)
- [Why Tipzy Matters](#why-tipzy-matters)
- [Key Features](#key-features)
- [Architecture](#architecture)
- [Smart Contract Structure](#smart-contract-structure)
- [Instructions](#instructions)
- [Account Structure](#account-structure)
- [Vault Mechanics](#vault-mechanics)
- [Paymaster System](#paymaster-system)
- [Security Features](#security-features)
- [Fee Structure](#fee-structure)
- [Events](#events)
- [Social Media Integration](#social-media-integration)
- [Deployment](#deployment)
- [Integration Guide](#integration-guide)
- [Testing](#testing)

## Overview

Tipzy transforms social interactions into blockchain onboarding opportunities by implementing a unique vault-based tipping mechanism where:
- Tips are sent to secure Program Derived Address (PDA) vaults
- Recipients can claim tips at their convenience, even without existing wallets
- The platform handles wallet creation and transaction fees through paymaster functionality
- Social platforms become gateways to decentralized finance

### Program ID
```
tipzyq7HX1EfJ6n6qkinPmBu8w2Y2nMk7zwhy9rdEuy
```

## Why Tipzy Matters

### 🌍 **Driving Global Blockchain Adoption**
Traditional blockchain onboarding is complex and intimidating. Tipzy removes friction by:
- **Zero-knowledge entry**: Recipients don't need existing wallets to receive tips
- **Social familiarity**: Uses existing social platforms users already understand
- **Gradual introduction**: Users learn blockchain concepts through simple tipping interactions
- **Network effects**: Each tip potentially onboards a new user to the ecosystem

### 🚀 **Utility for Emerging Blockchains**
For blockchain ecosystems seeking adoption, Tipzy provides:
- **Viral growth mechanism**: Social tipping creates organic user acquisition
- **Educational tool**: Users learn wallet management, token transfers, and DeFi concepts naturally
- **Community building**: Enables creators, communities, and projects to reward engagement
- **Cross-chain potential**: Architecture can be adapted to any blockchain ecosystem

### 💡 **Social Experiment Potential**
Tipzy enables unprecedented social and economic experiments:
- **Universal Basic Income (UBI) pilots**: Communities can distribute tokens to members
- **Social impact campaigns**: NGOs can reward positive behaviors or participation
- **Creator economies**: Direct fan-to-creator micropayments without platform intermediaries
- **Educational incentives**: Schools and organizations can reward learning with tokens
- **Community governance**: Token-based voting and participation rewards

## Key Features

### 🔒 **Secure Vault System**
- PDA vaults created from sender-recipient ID pairs ensure security
- Tips remain safe until claimed by the intended recipient
- Automatic vault derivation prevents unauthorized access

### 💳 **Paymaster Integration**
- Delegated transaction fee payment system
- Recipients don't need SOL for transaction fees to claim tips
- Seamless user experience for blockchain newcomers

### 🌐 **Multi-Asset Support**
- Native SOL tipping with instant transfers
- SPL token support for any Solana-based token
- Automatic Associated Token Account (ATA) creation

### 🛡️ **Trustless Operations**
- No custodial risk - all funds held in smart contract PDAs
- Open-source and auditable code
- Immutable smart contract logic

### 📱 **Social Platform Ready**
- Designed for Telegram bot integration
- Extensible to Discord, Twitter, and other platforms
- Simple command structure for user interactions

## Architecture

### Core Components

1. **Tip Vaults**: Individual PDAs for each sender-recipient pair
2. **Fee Vault**: Centralized fee collection and paymaster funding
3. **Associated Token Accounts**: Token storage for vault PDAs
4. **Paymaster System**: Delegated transaction fee payment

### Account Flow

```
Sender (via Social Platform)
├── /tip @recipient 0.5 SOL
├── Creates Tip Vault PDA (sender_id + recipient_id)
├── Transfers SOL/tokens to vault
└── Pays platform fee

Recipient
├── Receives notification
├── Claims through bot or web interface
├── Paymaster covers transaction fees
└── Receives assets in new/existing wallet
```

### Vault Architecture

Each tip creates a unique vault derived from:
```rust
seeds = [
    "tip_vault".as_bytes(),
    sender_id.as_bytes(),
    recipient_id.as_bytes()
]
```

This ensures:
- **Uniqueness**: Each sender-recipient pair has dedicated storage
- **Security**: Only the correct recipient can claim from their vault
- **Efficiency**: Direct vault addressing without external lookups

## Smart Contract Structure

### File Organization

```
src/
├── lib.rs              # Main program entry point
├── constants.rs        # Platform constants
├── contexts.rs         # Account contexts and events  
├── errors.rs           # Custom error definitions
├── utils.rs            # Helper functions
└── instructions/
    ├── transfer_sol_ix.rs      # Direct SOL transfers
    ├── tip_user_sol_ix.rs      # SOL tipping logic
    ├── claim_sol_tip_ix.rs     # SOL claiming logic
    ├── tip_user_token_ix.rs    # Token tipping logic
    └── claim_token_tip_ix.rs   # Token claiming logic
```

### Key Constants

```rust
// Vault Seeds
pub const TIP_VAULT: &str = "tip_vault";
pub const FEE_VAULT: &str = "fee_vault";

// Fee Structure
pub const FEE_BASIS_POINTS: u64 = 100; // 1% platform fee
```

## Instructions

### 1. Transfer SOL

Direct SOL transfer between accounts (used for paymaster funding).

**Parameters:**
- `amount: u64` - SOL amount in lamports

**Use Cases:**
- Funding paymaster accounts
- Direct peer-to-peer transfers
- Account setup and maintenance

### 2. Tip User SOL

Creates a SOL tip in a vault derived from sender and recipient IDs.

**Parameters:**
- `sender_id: String` - Unique sender identifier (e.g., Telegram user ID)
- `recipient_id: String` - Unique recipient identifier  
- `amount: u64` - Tip amount in lamports

**Process:**
1. Validates sender has sufficient SOL balance
2. Calculates 1% platform fee
3. Creates/accesses vault PDA from sender-recipient pair
4. Transfers net tip amount to vault
5. Transfers fee to global fee vault
6. Emits tip event for off-chain tracking

**Social Integration:**
```
Telegram: /tip @username 0.5
Discord: !tip @user#1234 1.0 SOL
Twitter: Reply with "tip 0.25 SOL"
```

### 3. Claim SOL Tip

Allows recipients to claim SOL from their vaults.

**Parameters:**
- `sender_id: String` - Original sender identifier
- `recipient_id: String` - Recipient identifier for vault derivation

**Process:**
1. Derives vault PDA from sender-recipient pair
2. Validates vault has SOL balance
3. Transfers entire vault balance to recipient
4. Uses paymaster to cover transaction fees
5. Emits claim event

**Paymaster Flow:**
- Paymaster account pre-funded with SOL
- Paymaster signs and pays for claim transaction
- Recipient receives full tip amount without fee deduction

### 4. Tip User Token

Creates a token tip in vault-associated token accounts.

**Parameters:**
- `sender_id: String` - Unique sender identifier
- `recipient_id: String` - Unique recipient identifier
- `amount: u64` - Token amount (accounting for token decimals)

**Process:**
1. Validates sender has sufficient token balance
2. Creates vault PDA and associated token account if needed
3. Calculates 1% platform fee in tokens
4. Transfers net tokens to vault token account
5. Transfers fee tokens to fee vault token account
6. Emits token tip event

**Token Support:**
- Any SPL token on Solana
- Automatic ATA creation for new tokens
- Decimal handling for various token types

### 5. Claim Token Tip

Allows recipients to claim tokens from vault token accounts.

**Parameters:**
- `sender_id: String` - Original sender identifier  
- `recipient_id: String` - Recipient identifier

**Process:**
1. Derives vault PDA and finds associated token account
2. Creates recipient token account if needed
3. Transfers all tokens from vault to recipient
4. Closes vault token account to reclaim rent
5. Sends reclaimed rent to fee vault
6. Uses paymaster for transaction fees

## Account Structure

### Tip Vault PDA

```rust
// Derived address, no stored state
// Holds SOL balance and owns associated token accounts
seeds = [
    "tip_vault".as_bytes(),
    sender_id.as_bytes(), 
    recipient_id.as_bytes()
]
```

### Fee Vault PDA

```rust
// Central fee collection account
seeds = ["fee_vault".as_bytes()]
```

### Associated Token Accounts

For each token tip, the system creates:
- **Vault Token Account**: Stores tipped tokens
- **Fee Vault Token Account**: Collects platform fees
- **Recipient Token Account**: Final destination for claimed tokens

## Vault Mechanics

### Creation and Derivation

Vaults are deterministically created using:
```rust
let (vault_pda, bump) = Pubkey::find_program_address(
    &[
        "tip_vault".as_bytes(),
        sender_id.as_bytes(),
        recipient_id.as_bytes(),
    ],
    &program_id,
);
```

### Security Properties

- **Deterministic**: Same inputs always generate same vault
- **Unique**: Each sender-recipient pair has dedicated vault  
- **Secure**: Only correct recipient can claim from vault
- **Auditable**: All vaults derivable and verifiable on-chain

### State Management

- **SOL Vaults**: Store lamports directly in PDA account
- **Token Vaults**: Use associated token accounts owned by PDA
- **Cleanup**: Token accounts closed after claiming to reclaim rent

## Paymaster System

### Architecture

The paymaster system enables gasless transactions for recipients:

```rust
// Paymaster account funded with SOL
let paymaster = Keypair::generate();

// Paymaster signs claim transactions on behalf of recipients
let transaction = Transaction::new_with_payer(
    &[claim_instruction],
    Some(&paymaster.pubkey())
);
```

### Benefits

- **Zero friction onboarding**: Recipients don't need SOL for gas
- **Better user experience**: Claim tips without understanding gas fees
- **Adoption catalyst**: Removes technical barriers for newcomers

### Implementation

1. **Funding**: Platform funds paymaster accounts with SOL
2. **Transaction Building**: Bot builds unsigned claim transactions
3. **Signing**: Paymaster signs to cover fees, recipient signs for authorization
4. **Execution**: Combined transaction executed with dual signatures

## Security Features

### Input Validation
- All amounts validated for non-zero values
- Sender balances verified before operations
- Overflow protection in fee calculations

### Access Control  
- Vault access restricted to correct recipient IDs
- PDA derivation prevents unauthorized claims
- Paymaster permissions isolated to fee payment

### Error Handling

```rust
pub enum Errors {
    InvalidArgument,        // Invalid input parameters
    InsufficientFunds,      // Insufficient SOL balance
    NonZero,               // Amount must be greater than zero
    InsufficientTokens,    // Insufficient token balance  
    Overflow,              // Mathematical overflow
    UnexpectedError,       // General operation failure
}
```

## Fee Structure

### Platform Fees
- **Rate**: 1% (100 basis points) on all tips
- **SOL tips**: Fee deducted before vault deposit
- **Token tips**: Fee transferred to fee vault token account
- **Purpose**: Platform development, paymaster funding, infrastructure

### Fee Distribution
Collected fees support:
- Paymaster account funding for gasless claims
- Platform development and maintenance
- Infrastructure costs (RPC, hosting, etc.)
- Community rewards and incentives

## Events

All operations emit comprehensive events for tracking and analytics:

### OnTipUserSol
```rust
pub struct OnTipUserSol {
    pub amount: u64,           // Net tip amount (after fees)
    pub vault: Pubkey,         // Vault PDA address
    pub sender: Pubkey,        // Sender wallet address
    pub message: String,       // Human-readable description
    pub timestamp: i64,        // Unix timestamp
}
```

### OnClaimSolTip  
```rust
pub struct OnClaimSolTip {
    pub amount: u64,           // Claimed amount
    pub vault: Pubkey,         // Vault PDA address
    pub recipient: Pubkey,     // Recipient wallet address  
    pub message: String,       // Human-readable description
    pub timestamp: i64,        // Unix timestamp
}
```

### OnTipUserToken
```rust
pub struct OnTipUserToken {
    pub amount: u64,                    // Token amount tipped
    pub vault: Pubkey,                  // Vault PDA address
    pub vault_token_account: Pubkey,    // Vault's token account
    pub sender: Pubkey,                 // Sender wallet address
    pub sender_token_account: Pubkey,   // Sender's token account
    pub mint: Pubkey,                   // Token mint address
    pub message: String,                // Human-readable description
    pub timestamp: i64,                 // Unix timestamp
}
```

### OnClaimTokenTip
```rust
pub struct OnClaimTokenTip {
    pub amount: u64,                       // Tokens claimed
    pub vault: Pubkey,                     // Vault PDA address
    pub vault_token_account: Pubkey,       // Vault's token account
    pub recipient: Pubkey,                 // Recipient wallet address
    pub recipient_token_account: Pubkey,   // Recipient's token account
    pub mint: Pubkey,                      // Token mint address
    pub message: String,                   // Human-readable description
    pub timestamp: i64,                    // Unix timestamp
}
```

## Social Media Integration

### Telegram Bot Implementation

**Command Structure:**
```
/tip @username 0.5 SOL
/tip @username 1000 USDC  
/balance
/claim
/wallet
```

**Bot Workflow:**
1. User sends tip command in group or DM
2. Bot parses command and validates amount
3. Bot prompts sender for transaction approval
4. Smart contract creates vault and transfers funds
5. Bot notifies recipient of pending tip
6. Recipient claims through bot interface

### Discord Integration

**Slash Commands:**
```
/tip @user#1234 0.25 SOL "Great contribution!"
/claim - Shows pending tips
/wallet - Wallet management
```

### Twitter/X Integration

**Mention-based Tipping:**
```
@tipzy_bot tip @recipient 0.1 SOL for this amazing thread! 🎁
```

### Universal Benefits

- **Familiar interfaces**: Users stay in platforms they know
- **Viral mechanics**: Public tips encourage participation  
- **Community building**: Tipping creates positive feedback loops
- **Educational opportunity**: Users learn blockchain concepts gradually

## Use Cases and Social Experiments

### 1. Creator Economy Revolution
- **Direct fan support**: Bypass platform fees and intermediaries
- **Micropayments**: Enable small tips that aren't viable with traditional payment systems
- **Global reach**: Send value across borders instantly
- **Community rewards**: Fans tip exceptional content automatically

### 2. Universal Basic Income Pilots
- **Community UBI**: Local communities can distribute tokens to members
- **Conditional cash transfers**: Reward specific behaviors or achievements
- **Educational incentives**: Tip students for completing courses or achieving goals
- **Volunteer recognition**: Reward community service with tokens

### 3. Social Impact Campaigns
- **Environmental rewards**: Tip users for eco-friendly actions
- **Health incentives**: Reward fitness goals or healthy behaviors
- **Civic engagement**: Tip for voting, volunteering, or civic participation
- **Disaster relief**: Rapidly distribute aid to affected communities

### 4. Gamified Learning
- **Educational platforms**: Teachers tip students for correct answers
- **Skill development**: Community rewards for completing tutorials
- **Language learning**: Native speakers tip learners for practice
- **Code education**: Tip developers for helping with problems

### 5. Community Governance
- **Participation rewards**: Tip active community members
- **Proposal incentives**: Reward quality governance proposals
- **Voting rewards**: Encourage participation in community decisions
- **Delegation rewards**: Tip good validators or delegates

## Getting Started

### Prerequisites

Set up your Solana development environment following the [Anchor Installation Guide](https://www.anchor-lang.com/docs/installation).

Required tools:
- **Rust** - Smart contract development language
- **Solana CLI** - Blockchain interaction tools  
- **Anchor Framework** - Solana development framework
- **Node.js** - Testing and integration tools

### Quick Setup Verification

```bash
# Verify installations
rustc --version
solana --version  
anchor --version
node --version

# Configure Solana (devnet for testing)
solana config set --url devnet
solana-keygen new
solana balance
```

## Deployment

### 1. Clone and Install
```bash
git clone <repository-url>
cd tipzy
npm install
```

### 2. Environment Setup
```bash
# Copy environment template
cp .env.example .env

# Edit .env with your keys
# WALLET_PRIVATE_KEY="" - Main wallet private key (base58)
# RECIPIENT_PRIVATE_KEY="" - Test recipient wallet (base58)  
```

### 3. Build and Test
```bash
# Build the program
anchor build

# Run test suite
anchor test
```

### 4. Deploy to Networks
```bash
# Deploy to devnet
anchor deploy --provider.cluster devnet

# Deploy to mainnet  
anchor deploy --provider.cluster mainnet-beta
```

### 5. Update Configuration
```toml
# Anchor.toml
[programs.devnet]
tipzy = "tipzyq7HX1EfJ6n6qkinPmBu8w2Y2nMk7zwhy9rdEuy"

[programs.mainnet]
tipzy = "tipzyq7HX1EfJ6n6qkinPmBu8w2Y2nMk7zwhy9rdEuy"
```

## Integration Guide

### Frontend Integration

**Install Dependencies:**
```bash
npm install @coral-xyz/anchor @solana/web3.js @solana/spl-token
```

**Basic Setup:**
```typescript
import { Program, AnchorProvider, BN } from '@coral-xyz/anchor';
import { PublicKey, Keypair } from '@solana/web3.js';

const programId = new PublicKey('tipzyq7HX1EfJ6n6qkinPmBu8w2Y2nMk7zwhy9rdEuy');
const connection = new Connection('https://api.mainnet-beta.solana.com');
```

**Send SOL Tip:**
```typescript
async function tipUserSOL(
    sender: Keypair,
    senderId: string,
    recipientId: string, 
    amount: number
) {
    await program.methods
        .tipUserSol(senderId, recipientId, new BN(amount * LAMPORTS_PER_SOL))
        .accounts({
            sender: sender.publicKey,
        })
        .signers([sender])
        .rpc();
}
```

**Claim SOL Tip:**
```typescript
async function claimSOLTip(
    recipient: Keypair,
    paymaster: Keypair,
    senderId: string,
    recipientId: string
) {
    const instruction = await program.methods
        .claimSolTip(senderId, recipientId)
        .accounts({
            recipient: recipient.publicKey,
        })
        .instruction();

    // Build transaction with paymaster as fee payer
    const tx = new Transaction().add(instruction);
    tx.feePayer = paymaster.publicKey;
    
    // Sign with both paymaster and recipient
    tx.partialSign(paymaster, recipient);
    
    return await connection.sendRawTransaction(tx.serialize());
}
```

**Send Token Tip:**
```typescript
async function tipUserToken(
    sender: Keypair,
    senderId: string,
    recipientId: string,
    mint: PublicKey,
    amount: number
) {
    await program.methods
        .tipUserToken(senderId, recipientId, new BN(amount))
        .accounts({
            sender: sender.publicKey,
            mint: mint,
            tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([sender])
        .rpc();
}
```

### Bot Integration Example

```typescript
// Telegram Bot Integration
bot.onText(/\/tip @(\w+) (\d*\.?\d+) (\w+)/, async (msg, match) => {
    const senderId = msg.from.id.toString();
    const recipientUsername = match[1];
    const amount = parseFloat(match[2]);
    const asset = match[3].toUpperCase();
    
    // Resolve recipient ID from username
    const recipientId = await resolveUsername(recipientUsername);
    
    if (asset === 'SOL') {
        await tipUserSOL(senderWallet, senderId, recipientId, amount);
        bot.sendMessage(msg.chat.id, 
            `✅ Tipped ${amount} SOL to @${recipientUsername}!`
        );
    }
});

bot.onText(/\/claim/, async (msg) => {
    const recipientId = msg.from.id.toString();
    
    // Find pending tips for user
    const tips = await findPendingTips(recipientId);
    
    if (tips.length > 0) {
        // Process claims with paymaster
        for (const tip of tips) {
            await claimSOLTip(
                userWallet, 
                paymaster, 
                tip.senderId, 
                recipientId
            );
        }
        
        bot.sendMessage(msg.chat.id, 
            `✅ Claimed ${tips.length} tips!`
        );
    }
});
```

## Testing

### Test Suite Overview

The comprehensive test suite covers:

```typescript
describe('tipzy', () => {
    // Test wallet funding and setup
    it('funds the paymaster account with 0.05 SOL');
    
    // Test SOL tipping flow
    it('deposits 0.5 SOL tip into PDA vault');
    it('claims 0.5 SOL tip from PDA vault');
    
    // Test token tipping flow  
    it('deposits 500,000 tokens into vault ATA');
    it('claims 500,000 tokens from vault ATA');
    
    // Test cleanup and maintenance
    it('returns remaining paymaster balance');
});
```

### Test Execution

```bash
# Run full test suite
anchor test

# Run specific tests
anchor test --skip-local-validator
```

### Key Test Features

- **Environment Variables**: Uses .env for private key management
- **Paymaster Testing**: Demonstrates gasless claiming mechanism
- **Token Support**: Tests both SOL and SPL token workflows
- **Cleanup**: Proper account cleanup and rent reclamation
- **Error Cases**: Validates error handling and edge cases

## Roadmap and Future Development

### Phase 1: Core Platform (Current)
- ✅ Smart contract development and testing
- ✅ Basic Telegram bot integration
- ✅ SOL and SPL token support
- ✅ Paymaster gasless claiming

### Phase 2: Enhanced Social Features
- 🔄 Discord and Twitter integrations
- 🔄 Group tipping and splitting features
- 🔄 Recurring tip scheduling
- 🔄 Tip leaderboards and analytics

### Phase 3: Advanced Functionality  
- 📋 Multi-chain support (Ethereum, Polygon, etc.)
- 📋 NFT tipping capabilities
- 📋 Streaming payments integration
- 📋 DeFi yield farming on tip balances

### Phase 4: Ecosystem Tools
- 📋 Creator dashboard and analytics
- 📋 Community governance features
- 📋 Plugin system for custom integrations
- 📋 Mobile app for direct wallet management

## Contributing

We welcome contributions from developers, social media integrators, and blockchain enthusiasts. Areas where we need help:

- **Social Platform Integrations**: Discord, Twitter/X, Reddit bots
- **Mobile Applications**: iOS and Android apps for tip management
- **Analytics Dashboard**: Track tipping trends and adoption metrics
- **Documentation**: Tutorials, guides, and educational content
- **Testing**: Edge case testing and security auditing

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Disclaimer

This software is provided as-is for experimental and educational purposes. Users should conduct their own security audits before using in production. Tipping cryptocurrencies involves financial risk and users should only tip amounts they can afford to lose.

## Community

- **GitHub**: https://github.com/AdedigbaOluwad1/tipzy
<!-- - **Discord**: [Community Server] -->
- **Twitter**: https://x.com/AdedigbaOluwad1
<!-- - **Telegram**: [Community Group] -->

---

**Built with ❤️ for global blockchain adoption on Solana**

*Tipzy: Where every social interaction becomes an opportunity for financial inclusion and blockchain education.*