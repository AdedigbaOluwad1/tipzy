use anchor_lang::solana_program::program::invoke_signed;

use super::*;

pub fn claim_sol_tip_ix(
    ctx: Context<ClaimSolTip>,
    sender_id: i64,
    recipient_id: i64,
) -> Result<()> {
    let vault = &ctx.accounts.vault;
    let recipient = &ctx.accounts.recipient;
    let bump = ctx.bumps.vault;
    let vault_balance = vault.lamports();

    // Ensure non-zero vault balance
    require!(vault_balance > 0, Errors::InsufficientFunds);

    // Transfer tip amount to receiver
    invoke_signed(
        &system_instruction::transfer(&vault.key(), &recipient.key(), vault_balance),
        &[
            vault.to_account_info(),
            recipient.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[
            &sender_id.to_le_bytes()[..],
            &recipient_id.to_le_bytes()[..],
            &[bump],
        ]],
    )?;

    msg!(
        "✅ Successfully disbursed tip of {} lamports from vault {} to recipient {}",
        vault_balance,
        vault.key.to_string(),
        recipient.key.to_string()
    );

    emit!(OnClaimSolTip {
        amount: vault_balance,
        recipient: recipient.key(),
        vault: vault.key(),
        message: format!(
            "✅ Successfully disbursed tip of {} lamports from vault {} to recipient {}",
            vault_balance,
            vault.key.to_string(),
            recipient.key.to_string()
        )
    });

    Ok(())
}
