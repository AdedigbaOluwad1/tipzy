use super::*;

pub fn claim_sol_tip_ix(
    ctx: Context<ClaimSolTip>,
    sender_id: i64,
    recipient_id: i64,
) -> Result<()> {
    let vault = &ctx.accounts.vault;
    let recipient = &ctx.accounts.recipient;
    let system_program = &ctx.accounts.system_program;
    let bump = ctx.bumps.vault;
    let vault_balance = vault.lamports();

    // Ensure non-zero vault balance
    require!(vault_balance > 0, Errors::InsufficientFunds);

    let vault_seeds: &[&[&[u8]]] = &[&[
        TIP_VAULT.as_bytes(),
        &sender_id.to_le_bytes()[..],
        &recipient_id.to_le_bytes()[..],
        &[bump],
    ]];

    utils::transfer_sol(
        &vault,
        &recipient,
        system_program,
        vault_balance,
        Some(vault_seeds),
    )?;

    let message = format!(
        "✅ Successfully disbursed tip of {} lamports from vault {} to recipient {}",
        vault_balance,
        vault.key(),
        recipient.key()
    );

    msg!("{}", message);

    emit!(OnClaimSolTip {
        amount: vault_balance,
        recipient: recipient.key(),
        vault: vault.key(),
        message,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}
