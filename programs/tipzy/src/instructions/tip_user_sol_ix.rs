use super::*;

pub fn tip_user_sol_ix(
    ctx: Context<TipUserSol>,
    _sender_id: i64,
    _recipient_id: i64,
    amount: u64,
) -> Result<()> {
    require!(amount > 0, Errors::InvalidArgument);

    let sender = &ctx.accounts.sender;
    let fee_account = &ctx.accounts.fee_account;
    let vault = &ctx.accounts.vault;

    // Ensure sender has enough lamports
    require!(
        **sender.lamports.borrow() >= amount,
        Errors::InsufficientFunds
    );

    // 1% fee
    let contract_fee = amount
        .checked_mul(1)
        .ok_or(Errors::Overflow)?
        .checked_div(100)
        .ok_or(Errors::Overflow)?;

    let total_amount = amount.checked_sub(contract_fee).ok_or(Errors::Overflow)?;

    invoke(
        &system_instruction::transfer(&sender.key(), &vault.key(), total_amount),
        &[
            sender.to_account_info(),
            vault.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    invoke(
        &system_instruction::transfer(&sender.key(), &fee_account.key(), contract_fee),
        &[
            sender.to_account_info(),
            fee_account.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    msg!(
        "✅ Successfully tipped {} lamports to vault {} from sender {}",
        amount,
        vault.key.to_string(),
        sender.key.to_string()
    );

    emit!(OnTipUserSol {
        amount,
        sender: sender.key(),
        vault: vault.key(),
        message: format!(
            "✅ Successfully tipped {} lamports to vault {} from sender {}",
            amount,
            vault.key.to_string(),
            sender.key.to_string()
        )
    });

    Ok(())
}
