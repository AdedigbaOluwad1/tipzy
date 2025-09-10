import * as anchor from '@coral-xyz/anchor';
import * as dotenv from 'dotenv';
import { Program } from '@coral-xyz/anchor';
import { Tipzy } from '../target/types/tipzy';
import { Keypair, PublicKey } from '@solana/web3.js';
import { bs58 } from '@coral-xyz/anchor/dist/cjs/utils/bytes';
import { BN } from 'bn.js';
import { TOKEN_PROGRAM_ID } from '@coral-xyz/anchor/dist/cjs/utils/token';
import { getAssociatedTokenAddressSync } from '@solana/spl-token';

dotenv.config();

describe('tipzy', () => {
	// Set up Anchor provider and program
	anchor.setProvider(anchor.AnchorProvider.env());
	const provider = anchor.getProvider();
	const program = anchor.workspace.tipzy as Program<Tipzy>;

	// Load keypairs
	const sender = Keypair.fromSecretKey(
		bs58.decode(process.env.WALLET_PRIVATE_KEY!)
	);
	const recipient = Keypair.fromSecretKey(
		bs58.decode(process.env.RECIPIENT_PRIVATE_KEY!)
	);

	const senderId = new BN('9223372036854775824');
	const recipientId = new BN('9223372036854775824');

	// Derived PDA for tip vault
	const [vault] = PublicKey.findProgramAddressSync(
		[
			senderId.toArrayLike(Buffer, 'le', 8),
			recipientId.toArrayLike(Buffer, 'le', 8),
		],
		program.programId
	);

	const mint = new PublicKey('5BYUAvfxfBRvvAePQDT2Mew74pjmz4KMe4L4CFMfx8DQ');

	it('deposits 0.5 SOL tip into the PDA vault derived from the sender/recipient pair', async () => {
		const amount = new BN(0.5 * anchor.web3.LAMPORTS_PER_SOL);

		const txSig = await program.methods
			.tipUserSol(senderId, recipientId, amount)
			.accounts({
				sender: sender.publicKey,
				vault,
        feeAccount: new PublicKey('14Q3ynXiU8uUykLUaEwQTYESvxDzpw4KF9aF9FWH9DLS')
			})
			.signers([sender])
			.rpc();

		console.log('✅ Tip transaction signature:', txSig);
	});

	it('claims 0.5 SOL tip from PDA vault derived from the sender/recipient pair', async () => {
		const txSig = await program.methods
			.claimSolTip(senderId, recipientId)
			.accounts({
				recipient: recipient.publicKey,
				vault,
			})
			.rpc({ skipPreflight: true });

		console.log('✅ Claim transaction signature:', txSig);
	});

	it('deposits 5000 tokens into the PDA vault ata derived from the sender/recipient pair', async () => {
		const amount = new BN(5_000 * anchor.web3.LAMPORTS_PER_SOL);

		const txSig = await program.methods
			.tipUserToken(senderId, recipientId, amount)
			.accounts({
				sender: sender.publicKey,
				mint,
				senderTokenAccount: new PublicKey(
					'B1CpM7wc9wTYKoebFJappsYFcDhvXZWPe1abSmHw8TQm'
				),
				program: TOKEN_PROGRAM_ID,
				vault,
			})
			.signers([sender])
			.rpc();

		console.log('✅ Tip transaction signature:', txSig);
	});

	it("claims 5000 tokens from the vault's ATA derived from the sender/recipient pair and closes the vault's ATA", async () => {
		const txSig = await program.methods
			.claimTokenTip(senderId, recipientId)
			.accounts({
				recipient: recipient.publicKey,
				mint,
				vaultTokenAccount: getAssociatedTokenAddressSync(mint, vault, true),
				program: TOKEN_PROGRAM_ID,
				vault,
			})
			.rpc({ skipPreflight: true });

		console.log('✅ Claim transaction signature:', txSig);
	});
});
