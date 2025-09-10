import * as anchor from '@coral-xyz/anchor';
import * as dotenv from 'dotenv';
import { Program } from '@coral-xyz/anchor';
import { Tipzy } from '../target/types/tipzy';
import {
	clusterApiUrl,
	Connection,
	Keypair,
	LAMPORTS_PER_SOL,
	PublicKey,
	Transaction,
} from '@solana/web3.js';
import { bs58 } from '@coral-xyz/anchor/dist/cjs/utils/bytes';
import { BN } from 'bn.js';
import { TOKEN_PROGRAM_ID } from '@coral-xyz/anchor/dist/cjs/utils/token';

dotenv.config();

describe('tipzy', () => {
	// Constants
	const TIP_VAULT = 'tip_vault';
	const MINT_ADDRESS = '5BYUAvfxfBRvvAePQDT2Mew74pjmz4KMe4L4CFMfx8DQ';
	const SENDER_ID = '9223372036854775824';
	const RECIPIENT_ID = '9223372036854775824';
	const SOL_TIP_AMOUNT = new BN(0.5 * anchor.web3.LAMPORTS_PER_SOL);
	const TOKEN_TIP_AMOUNT = new BN(500_000 * anchor.web3.LAMPORTS_PER_SOL);

	// Setup
	anchor.setProvider(anchor.AnchorProvider.env());
	const program = anchor.workspace.tipzy as Program<Tipzy>;
	const connection = new Connection(clusterApiUrl('devnet'));

	// Keypairs
	const sender = Keypair.fromSecretKey(
		bs58.decode(process.env.WALLET_PRIVATE_KEY!)
	);
	const recipient = Keypair.fromSecretKey(
		bs58.decode(process.env.RECIPIENT_PRIVATE_KEY!)
	);
	const payMaster = Keypair.generate();

	const mint = new PublicKey(MINT_ADDRESS);

	// Helper function for transaction confirmation
	const confirmTransaction = async (signature: string) => {
		const { blockhash, lastValidBlockHeight } =
			await connection.getLatestBlockhash();

		await connection.confirmTransaction(
			{
				signature,
				blockhash,
				lastValidBlockHeight,
			},
			'confirmed'
		);
	};

	// Helper function to execute transaction with multiple signers
	const executeTransaction = async (
		instruction: anchor.web3.TransactionInstruction,
		signers: Keypair[],
		feePayer: Keypair = payMaster
	): Promise<string> => {
		const tx = new Transaction();
		tx.add(instruction);

		const { blockhash, lastValidBlockHeight } =
			await connection.getLatestBlockhash();

		tx.recentBlockhash = blockhash;
		tx.feePayer = feePayer.publicKey;

		// Sign with all provided signers
		signers.forEach((signer) => tx.partialSign(signer));

		const txSig = await connection.sendRawTransaction(tx.serialize(), {
			skipPreflight: true,
		});

		await confirmTransaction(txSig);
		return txSig;
	};

	it('funds the paymaster account with 0.05 SOL', async () => {
		const txSig = await program.methods
			.transferSol(new BN(0.05 * LAMPORTS_PER_SOL))
			.accounts({
				sender: sender.publicKey,
				recipient: payMaster.publicKey,
			})
			.signers([sender])
			.rpc();

		console.log('✅ Paymaster account funded successfully', txSig);
	});

	it('deposits 0.5 SOL tip into the PDA vault derived from the sender/recipient pair', async () => {
		const txSig = await program.methods
			.tipUserSol(SENDER_ID, RECIPIENT_ID, SOL_TIP_AMOUNT)
			.accounts({
				sender: sender.publicKey,
			})
			.signers([sender])
			.rpc();

		console.log('✅ SOL tip transaction signature:', txSig);
	});

	it('claims 0.5 SOL tip from PDA vault derived from the sender/recipient pair', async () => {
		const instruction = await program.methods
			.claimSolTip(SENDER_ID, RECIPIENT_ID)
			.accounts({
				recipient: recipient.publicKey,
			})
			.instruction();

		const txSig = await executeTransaction(instruction, [payMaster, recipient]);
		console.log('✅ SOL claim transaction signature:', txSig);
	});

	it('deposits 500,000 tokens into the PDA vault ATA derived from the sender/recipient pair', async () => {
		const txSig = await program.methods
			.tipUserToken(SENDER_ID, RECIPIENT_ID, TOKEN_TIP_AMOUNT)
			.accounts({
				sender: sender.publicKey,
				mint,
				tokenProgram: TOKEN_PROGRAM_ID,
			})
			.signers([sender])
			.rpc();

		console.log('✅ Token tip transaction signature:', txSig);
	});

	it("claims 500,000 tokens from the vault's ATA derived from the sender/recipient pair and closes the vault's ATA", async () => {
		const instruction = await program.methods
			.claimTokenTip(SENDER_ID, RECIPIENT_ID)
			.accounts({
				recipient: recipient.publicKey,
				mint,
				tokenProgram: TOKEN_PROGRAM_ID,
			})
			.instruction();

		const txSig = await executeTransaction(instruction, [payMaster, recipient]);
		console.log('✅ Token claim transaction signature:', txSig);
	});

	it('returns remaining fee in paymaster account to the sender', async () => {
		console.log('⏳ Waiting 3 seconds for previous transactions to settle...');
		await new Promise((resolve) => setTimeout(resolve, 3000));

		const payMasterBalance = await connection.getBalance(payMaster.publicKey);
		const instruction = await program.methods
			.transferSol(new BN(payMasterBalance))
			.accounts({
				sender: payMaster.publicKey,
				recipient: sender.publicKey,
			})
			.instruction();

		const txSig = await executeTransaction(
			instruction,
			[payMaster, sender],
			sender
		);
		console.log('✅ Paymaster account funded successfully', txSig);
	});
});
