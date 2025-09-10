use super::*;

pub fn transfer_sol_ix(ctx: Context<TransferSol>, amount: u64) -> Result<()> {
    if amount == 0 {
        return Err(ProgramError::InvalidArgument.into());
    }

    let fee_account = &ctx.accounts.fee_account;
    let sender = &ctx.accounts.sender;
    let recipient = &ctx.accounts.recipient;
    let contract_fee = 1_000_000;
    let total_amount = amount.checked_add(contract_fee).ok_or(Errors::Overflow)?;
    let system_program = &ctx.accounts.system_program;

    // Ensure sender has enough funds
    if **sender.lamports.borrow() < total_amount {
        return Err(Errors::InsufficientFunds.into());
    }

    let deduct_contract_fee_ix =
        system_instruction::transfer(&sender.key(), &fee_account.key(), contract_fee);

    let transfer_ix = system_instruction::transfer(&sender.key(), &recipient.key(), amount);

    invoke(
        &transfer_ix,
        &[
            sender.to_account_info(),
            recipient.to_account_info(),
            ctx.accounts.system_program.to_account_info().clone(),
        ],
    )?;

    invoke(
        &deduct_contract_fee_ix,
        &[
            sender.to_account_info(),
            fee_account.to_account_info(),
            system_program.to_account_info().clone(),
        ],
    )?;

    msg!(
        "Transferred {} lamports with a custom fee of {} lamports.",
        amount,
        contract_fee
    );
    Ok(())
}
