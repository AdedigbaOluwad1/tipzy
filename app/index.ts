import 'dotenv/config';
import { clusterApiUrl, Connection, Keypair, PublicKey } from '@solana/web3.js';
import { AnchorProvider, Program } from '@coral-xyz/anchor';
import { Tipzy } from '../target/types/tipzy';
import tipzyIdl from '../target/idl/tipzy.json';

import * as dotenv from 'dotenv';
import { BN } from 'bn.js';
import { bs58 } from '@coral-xyz/anchor/dist/cjs/utils/bytes';
import NodeWallet from '@coral-xyz/anchor/dist/cjs/nodewallet';

dotenv.config();

function test() {
	const connection = new Connection(clusterApiUrl('devnet'));

	// Create a wallet/keypair for the provider
	const wallet = Keypair.fromSecretKey(
		bs58.decode(process.env.WALLET_PRIVATE_KEY!)
	);

	// Create provider
	const provider = new AnchorProvider(connection, new NodeWallet(wallet), {
		commitment: 'confirmed',
	});

	const program = new Program<Tipzy>(tipzyIdl, provider);

	// program.addEventListener('onTipUserSol', (data) => {
	// 	console.log(data);
	// });

	// program.addEventListener('onClaimSolTip', (data) => {
	// 	console.log(data);
	// });

	// program.addEventListener('onTipUserToken', (data) => {
	// 	console.log(data);
	// });

	// program.addEventListener('onClaimTokenTip', (data) => {
	// 	console.log(data);
	// });

	const senderId = new BN('7038354652');
	const recipientId = new BN('5085480202');

	// Derived PDA for tip vault
	const [vault] = PublicKey.findProgramAddressSync(
		[
			senderId.toArrayLike(Buffer, 'le', 8),
			recipientId.toArrayLike(Buffer, 'le', 8),
		],
		program.programId
	);

	program.methods
		.claimSolTip(senderId, recipientId)
		.accounts({
			vault,
			recipient: Keypair.fromSecretKey(
				bs58.decode(process.env.WALLET_PRIVATE_KEY!)
			).publicKey,
		})
		.rpc();
}

test();
