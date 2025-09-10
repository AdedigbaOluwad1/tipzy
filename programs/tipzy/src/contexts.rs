use super::*;

#[derive(Accounts)]
pub struct TransferSol<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,

    #[account(mut)]
    pub recipient: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[event_cpi]
#[derive(Accounts)]
#[instruction(sender_id: String, recipient_id: String)]
pub struct TipUserSol<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,

    #[account(
        mut,
        seeds = [
            TIP_VAULT.as_bytes(),
            &sender_id.as_bytes(),
            &recipient_id.as_bytes()
        ],
        bump,
    )]
    /// CHECK: This PDA is just used to hold lamports, no state.
    pub vault: SystemAccount<'info>,

    #[account(mut, seeds = [FEE_VAULT.as_bytes()], bump)]
    /// CHECK: validated in the program
    pub fee_vault: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[event]
pub struct OnTipUserSol {
    pub amount: u64,
    pub vault: Pubkey,
    pub sender: Pubkey,
    pub message: String,
    pub timestamp: i64,
}

#[event_cpi]
#[derive(Accounts)]
#[instruction(sender_id: String, recipient_id: String)]
pub struct ClaimSolTip<'info> {
    #[account(mut)]
    pub recipient: Signer<'info>,

    #[account(
        mut,
        seeds = [
            TIP_VAULT.as_bytes(),
            &sender_id.as_bytes(),
            &recipient_id.as_bytes()
        ],
        bump,
    )]
    pub vault: SystemAccount<'info>,

    #[account(mut, seeds = [FEE_VAULT.as_bytes()], bump)]
    /// CHECK: validated in the program  
    pub fee_vault: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[event]
pub struct OnClaimSolTip {
    pub amount: u64,
    pub vault: Pubkey,
    pub recipient: Pubkey,
    pub message: String,
    pub timestamp: i64,
}

#[event_cpi]
#[derive(Accounts)]
#[instruction(sender_id: String, recipient_id: String)]
pub struct TipUserToken<'info> {
    #[account(
        init_if_needed,
        payer = sender,
        associated_token::mint = mint,
        associated_token::authority = vault,
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = sender,
        associated_token::mint = mint,
        associated_token::authority = fee_vault,
    )]
    pub fee_vault_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub sender: Signer<'info>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = sender
    )]
    pub sender_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [
            TIP_VAULT.as_bytes(),
            &sender_id.as_bytes(),
            &recipient_id.as_bytes()
        ],
        bump,
    )]
    /// CHECK: PDA — not signer
    pub vault: SystemAccount<'info>,

    #[account(mut, seeds = [FEE_VAULT.as_bytes()], bump)]
    /// CHECK: validated in the program
    pub fee_vault: AccountInfo<'info>,

    pub mint: InterfaceAccount<'info, Mint>,

    pub associated_token_program: Program<'info, AssociatedToken>,

    pub token_program: Interface<'info, TokenInterface>,

    pub rent: Sysvar<'info, Rent>,

    pub system_program: Program<'info, System>,
}

#[event]
pub struct OnTipUserToken {
    pub amount: u64,

    pub vault: Pubkey,
    pub vault_token_account: Pubkey,

    pub sender: Pubkey,
    pub sender_token_account: Pubkey,

    pub mint: Pubkey,
    pub message: String,
    pub timestamp: i64,
}

#[event_cpi]
#[derive(Accounts)]
#[instruction(sender_id: String, recipient_id: String)]
pub struct ClaimTokenTip<'info> {
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = vault
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub recipient: Signer<'info>,

    #[account(
        init_if_needed,
        payer = recipient,
        associated_token::mint = mint,
        associated_token::authority = recipient
    )]
    pub recipient_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [
            TIP_VAULT.as_bytes(),
            &sender_id.as_bytes(),
            &recipient_id.as_bytes()
        ],
        bump,
    )]
    /// CHECK: PDA — not signer
    pub vault: SystemAccount<'info>,

    #[account(mut, seeds = [FEE_VAULT.as_bytes()], bump)]
    /// CHECK: validated in the program
    pub fee_vault: AccountInfo<'info>,

    pub mint: InterfaceAccount<'info, Mint>,

    pub associated_token_program: Program<'info, AssociatedToken>,

    pub token_program: Interface<'info, TokenInterface>,

    pub rent: Sysvar<'info, Rent>,

    pub system_program: Program<'info, System>,
}

#[event]
pub struct OnClaimTokenTip {
    pub amount: u64,

    pub vault: Pubkey,
    pub vault_token_account: Pubkey,

    pub recipient: Pubkey,
    pub recipient_token_account: Pubkey,

    pub mint: Pubkey,
    pub message: String,
    pub timestamp: i64,
}
