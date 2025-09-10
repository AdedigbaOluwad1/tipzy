use super::*;

pub fn transfer_sol_ix(ctx: Context<TransferSol>, amount: u64) -> Result<()> {
    // Ensure non-zero transfer amount
    require!(amount > 0, Errors::NonZero);

    let sender = &ctx.accounts.sender;
    let recipient = &ctx.accounts.recipient;
    let system_program = &ctx.accounts.system_program;

    // Ensure sender has enough funds
    require!(sender.lamports() >= amount, Errors::InsufficientFunds);

    // Transfer amount to recipient
    utils::transfer_sol(
        &sender.to_account_info(),
        &recipient.to_account_info(),
        &system_program.to_account_info(),
        amount,
        None,
    )?;

    msg!("Transferred {} lamports with a fee of 0 lamports.", amount);

    Ok(())
}
