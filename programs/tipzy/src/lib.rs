#![allow(unexpected_cfgs)]

use anchor_lang::{prelude::*, system_program};
use anchor_spl::{
    associated_token::AssociatedToken,
    token,
    token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked},
};

pub mod constants;
pub mod contexts;
pub mod errors;
pub mod instructions;
pub mod utils;

pub use constants::*;
pub use contexts::*;
pub use errors::*;
pub use instructions::*;

declare_id!("tipzyq7HX1EfJ6n6qkinPmBu8w2Y2nMk7zwhy9rdEuy");

#[program]
pub mod tipzy {
    use super::*;

    pub fn transfer_sol(ctx: Context<TransferSol>, amount: u64) -> Result<()> {
        transfer_sol_ix(ctx, amount)
    }

    pub fn tip_user_sol(
        ctx: Context<TipUserSol>,
        sender_id: String,
        recipient_id: String,
        amount: u64,
    ) -> Result<()> {
        tip_user_sol_ix(ctx, sender_id, recipient_id, amount)
    }

    pub fn claim_sol_tip(
        ctx: Context<ClaimSolTip>,
        sender_id: String,
        recipient_id: String,
    ) -> Result<()> {
        claim_sol_tip_ix(ctx, sender_id, recipient_id)
    }

    pub fn tip_user_token(
        ctx: Context<TipUserToken>,
        sender_id: String,
        recipient_id: String,
        amount: u64,
    ) -> Result<()> {
        tip_user_token_ix(ctx, sender_id, recipient_id, amount)
    }

    pub fn claim_token_tip(
        ctx: Context<ClaimTokenTip>,
        sender_id: String,
        recipient_id: String,
    ) -> Result<()> {
        claim_token_tip_ix(ctx, sender_id, recipient_id)
    }
}
