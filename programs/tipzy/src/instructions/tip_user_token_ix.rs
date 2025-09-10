use super::*;

pub fn tip_user_token_ix(
    ctx: Context<TipUserToken>,
    _sender_id: i64,
    _recipient_id: i64,
    amount: u64,
) -> Result<()> {
    let sender_token_account = &ctx.accounts.sender_token_account;
    let sender: &Signer<'_> = &ctx.accounts.sender;
    let vault = &ctx.accounts.vault;
    let vault_token_account = &ctx.accounts.vault_token_account;
    let tipzy_fee_vault_token_account = &ctx.accounts.tipzy_fee_vault_token_account;
    let token_program = &ctx.accounts.token_program;

    // Ensure sender has enough tokens
    require!(
        sender_token_account.amount >= amount,
        Errors::InsufficientTokens
    );

    // 1% fee
    let contract_fee = amount
        .checked_mul(1)
        .ok_or(Errors::Overflow)?
        .checked_div(100)
        .ok_or(Errors::Overflow)?;

    let total_amount = amount.checked_sub(contract_fee).ok_or(Errors::Overflow)?;

    let cpi_accounts = token::Transfer {
        from: sender_token_account.to_account_info(),
        to: vault_token_account.to_account_info(),
        authority: sender.to_account_info(),
    };

    let fee_cpi_accounts = token::Transfer {
        from: sender_token_account.to_account_info(),
        to: tipzy_fee_vault_token_account.to_account_info(),
        authority: sender.to_account_info(),
    };

    let cpi_ctx: CpiContext<'_, '_, '_, '_, token::Transfer<'_>> =
        CpiContext::new(token_program.to_account_info(), cpi_accounts);

    let fee_cpi_ctx = CpiContext::new(token_program.to_account_info(), fee_cpi_accounts);

    token::transfer(cpi_ctx, total_amount)?;

    token::transfer(fee_cpi_ctx, contract_fee)?;

    msg!(
        "✅ Successfully tipped {} tokens to vault {} from sender {}, mint {}",
        amount,
        vault.key.to_string(),
        sender.key.to_string(),
        sender_token_account.mint.key().to_string()
    );

    emit!(OnTipUserToken {
        amount: amount,
        mint: sender_token_account.mint.key(),
        sender: sender.key(),
        sender_token_account: sender_token_account.key(),
        vault: vault.key(),
        vault_token_account: vault_token_account.key(),
        message: format!(
            "✅ Successfully tipped {} tokens to vault {} from sender {}, mint {}",
            amount,
            vault.key.to_string(),
            sender.key.to_string(),
            sender_token_account.mint.key().to_string()
        )
    });

    Ok(())
}
