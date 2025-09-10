use super::*;

pub fn claim_token_tip_ix(
    ctx: Context<ClaimTokenTip>,
    sender_id: i64,
    recipient_id: i64,
) -> Result<()> {
    let recipient_token_account = &ctx.accounts.recipient_token_account;
    let recipient = &ctx.accounts.recipient;
    let mint = &ctx.accounts.mint;
    let vault = &ctx.accounts.vault;
    let vault_token_account = &ctx.accounts.vault_token_account;
    let fee_vault = &ctx.accounts.fee_vault;
    let token_program = &ctx.accounts.token_program;

    let amount = vault_token_account.amount;
    let bump = ctx.bumps.vault;

    let signer_seeds: &[&[&[u8]]] = &[&[
        TIP_VAULT.as_bytes(),
        &sender_id.to_le_bytes()[..],
        &recipient_id.to_le_bytes()[..],
        &[bump],
    ]];

    // Ensure token vault has enough tokens
    require!(amount > 0, Errors::InsufficientTokens);

    // Transfer tokens from vault to recipient
    utils::transfer_tokens(
        &vault_token_account,
        &recipient_token_account,
        &vault,
        mint,
        token_program,
        amount,
        Some(signer_seeds),
    )?;

    // Close the vault token account and send remaining lamports to fee vault
    let close_vault_cpi_accounts = token::CloseAccount {
        account: vault_token_account.to_account_info(),
        destination: fee_vault.to_account_info(),
        authority: vault.to_account_info(),
    };

    let close_vault_cpi_ctx = CpiContext::new_with_signer(
        token_program.to_account_info(),
        close_vault_cpi_accounts,
        signer_seeds,
    );

    token::close_account(close_vault_cpi_ctx)?;

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    msg!(
        "✅ Successfully disbursed {} tokens from vault {} to recipient {}, mint {}",
        amount,
        vault.key().to_string(),
        recipient.key().to_string(),
        mint.key().to_string()
    );

    emit!(OnClaimTokenTip {
        amount,
        mint: mint.key(),
        recipient: recipient.key(),
        recipient_token_account: recipient_token_account.key(),
        vault: vault.key(),
        vault_token_account: vault_token_account.key(),
        message: format!(
            "✅ Successfully disbursed {} tokens from vault {} to recipient {}, mint {}",
            amount,
            vault.key().to_string(),
            recipient.key().to_string(),
            mint.key().to_string()
        ),
        timestamp
    });

    Ok(())
}
