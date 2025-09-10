use super::*;

pub fn tip_user_token_ix(
    ctx: Context<TipUserToken>,
    _sender_id: String,
    _recipient_id: String,
    amount: u64,
) -> Result<()> {
    let sender_token_account = &ctx.accounts.sender_token_account;
    let sender = &ctx.accounts.sender;
    let vault = &ctx.accounts.vault;
    let vault_token_account = &ctx.accounts.vault_token_account;
    let fee_vault_token_account = &ctx.accounts.fee_vault_token_account;
    let mint = &ctx.accounts.mint;
    let token_program = &ctx.accounts.token_program;

    // Ensure sender has enough tokens
    require!(
        sender_token_account.amount >= amount,
        Errors::InsufficientTokens
    );

    // Calculate contract fee using basis points (1% = 100 basis points)
    let contract_fee = amount
        .checked_mul(FEE_BASIS_POINTS)
        .ok_or(Errors::Overflow)?
        .checked_div(10_000) // basis points to percentage
        .ok_or(Errors::Overflow)?;

    let net_amount = amount.checked_sub(contract_fee).ok_or(Errors::Overflow)?;

    // Transfer net amount to vault
    utils::transfer_tokens(
        sender_token_account,
        vault_token_account,
        &sender.to_account_info(),
        mint,
        token_program,
        net_amount,
        None,
    )?;

    // Transfer fee to fee vault
    utils::transfer_tokens(
        sender_token_account,
        fee_vault_token_account,
        &sender.to_account_info(),
        mint,
        token_program,
        contract_fee,
        None,
    )?;

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    let message = format!(
        "✅ Successfully tipped {} tokens to vault {} from sender {}, mint {}",
        amount,
        vault.key(),
        sender.key(),
        mint.key()
    );

    msg!("{}", message);

    emit!(OnTipUserToken {
        amount,
        mint: mint.key(),
        sender: sender.key(),
        sender_token_account: sender_token_account.key(),
        vault: vault.key(),
        vault_token_account: vault_token_account.key(),
        message,
        timestamp,
    });

    Ok(())
}
