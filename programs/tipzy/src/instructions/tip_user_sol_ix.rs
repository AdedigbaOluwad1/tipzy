use super::*;

pub fn tip_user_sol_ix(
    ctx: Context<TipUserSol>,
    _sender_id: String,
    _recipient_id: String,
    amount: u64,
) -> Result<()> {
    require!(amount > 0, Errors::InvalidArgument);

    let sender = &ctx.accounts.sender;
    let fee_vault = &ctx.accounts.fee_vault;
    let vault = &ctx.accounts.vault;
    let system_program = &ctx.accounts.system_program;

    // Ensure sender has enough lamports
    require!(
        **sender.lamports.borrow() >= amount,
        Errors::InsufficientFunds
    );

    // Calculate contract fee using basis points (1% = 100 basis points)
    let contract_fee = amount
        .checked_mul(FEE_BASIS_POINTS)
        .ok_or(Errors::Overflow)?
        .checked_div(10_000) // basis points to percentage
        .ok_or(Errors::Overflow)?;

    let tip_amount = amount.checked_sub(contract_fee).ok_or(Errors::Overflow)?;

    utils::transfer_sol(
        &sender.to_account_info(),
        &vault.to_account_info(),
        system_program,
        tip_amount,
        None,
    )?;

    utils::transfer_sol(
        &sender.to_account_info(),
        &fee_vault.to_account_info(),
        system_program,
        contract_fee,
        None,
    )?;

    let clock = Clock::get()?;
    let timestamp = clock.unix_timestamp;

    msg!(
        "✅ Successfully tipped {} lamports to vault {} from sender {} (fee: {})",
        tip_amount,
        vault.key().to_string(),
        sender.key().to_string(),
        contract_fee
    );

    emit!(OnTipUserSol {
        amount: tip_amount,
        sender: sender.key(),
        vault: vault.key(),
        message: format!(
            "✅ Successfully tipped {} lamports to vault {} from sender {} (fee: {})",
            tip_amount,
            vault.key().to_string(),
            sender.key().to_string(),
            contract_fee
        ),
        timestamp
    });

    Ok(())
}
