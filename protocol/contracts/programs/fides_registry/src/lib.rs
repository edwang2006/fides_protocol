use anchor_lang::prelude::*;

declare_id!("DKcmggxS55cdVT74gNuv2oVrNnAxW3iyDV1noaccQGF5");

// Account size for the UserIntent PDA, including the 8-byte Anchor discriminator.
const USER_INTENT_SPACE: usize = 8 + 32 + 32 + 32 + 1 + 1 + 8 + 8 + 1;

#[program]
pub mod fides_registry {
    use super::*;

    // Registers a new user-owned intent PDA keyed by the owner's pubkey and intent id.
    pub fn register_intent(
        ctx: Context<RegisterIntent>,
        intent_id: [u8; 32],
        constraint_hash: [u8; 32],
        constraint_type: u8,
    ) -> Result<()> {
        require!(constraint_type <= 2, FidesRegistryError::InvalidConstraintType);

        let now = Clock::get()?.unix_timestamp;
        let intent = &mut ctx.accounts.intent;

        intent.owner = ctx.accounts.owner.key();
        intent.intent_id = intent_id;
        intent.constraint_hash = constraint_hash;
        intent.constraint_type = constraint_type;
        intent.is_active = true;
        intent.created_at = now;
        intent.updated_at = now;
        intent.bump = ctx.bumps.intent;

        emit!(IntentRegistered {
            owner: intent.owner,
            intent_id: intent.intent_id,
            constraint_type: intent.constraint_type,
        });

        Ok(())
    }

    // Updates the stored constraint metadata for an existing user intent PDA.
    pub fn update_intent(
        ctx: Context<UpdateIntent>,
        constraint_hash: [u8; 32],
        constraint_type: u8,
    ) -> Result<()> {
        require!(constraint_type <= 2, FidesRegistryError::InvalidConstraintType);

        let now = Clock::get()?.unix_timestamp;
        let intent = &mut ctx.accounts.intent;

        intent.constraint_hash = constraint_hash;
        intent.constraint_type = constraint_type;
        intent.updated_at = now;

        emit!(IntentUpdated {
            owner: intent.owner,
            intent_id: intent.intent_id,
            updated_at: intent.updated_at,
        });

        Ok(())
    }

    // Marks an existing user intent PDA as inactive without deleting the account.
    pub fn deactivate_intent(ctx: Context<DeactivateIntent>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let intent = &mut ctx.accounts.intent;

        intent.is_active = false;
        intent.updated_at = now;

        emit!(IntentDeactivated {
            owner: intent.owner,
            intent_id: intent.intent_id,
        });

        Ok(())
    }
}

// PDA account that stores the canonical on-chain record for a user intent constraint.
#[account]
pub struct UserIntent {
    pub owner: Pubkey,
    pub intent_id: [u8; 32],
    pub constraint_hash: [u8; 32],
    pub constraint_type: u8,
    pub is_active: bool,
    pub created_at: i64,
    pub updated_at: i64,
    pub bump: u8,
}

// Accounts for registering a new intent PDA.
#[derive(Accounts)]
#[instruction(intent_id: [u8; 32])]
pub struct RegisterIntent<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = USER_INTENT_SPACE,
        seeds = [b"intent", owner.key().as_ref(), intent_id.as_ref()],
        bump
    )]
    pub intent: Account<'info, UserIntent>,
    pub system_program: Program<'info, System>,
}

// Accounts for updating an existing intent PDA owned by the signer.
#[derive(Accounts)]
pub struct UpdateIntent<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        has_one = owner,
        seeds = [b"intent", owner.key().as_ref(), intent.intent_id.as_ref()],
        bump = intent.bump
    )]
    pub intent: Account<'info, UserIntent>,
}

// Accounts for deactivating an existing intent PDA owned by the signer.
#[derive(Accounts)]
pub struct DeactivateIntent<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        has_one = owner,
        seeds = [b"intent", owner.key().as_ref(), intent.intent_id.as_ref()],
        bump = intent.bump
    )]
    pub intent: Account<'info, UserIntent>,
}

// Event emitted when a new intent PDA is created.
#[event]
pub struct IntentRegistered {
    pub owner: Pubkey,
    pub intent_id: [u8; 32],
    pub constraint_type: u8,
}

// Event emitted when an existing intent PDA is updated.
#[event]
pub struct IntentUpdated {
    pub owner: Pubkey,
    pub intent_id: [u8; 32],
    pub updated_at: i64,
}

// Event emitted when an intent PDA is deactivated.
#[event]
pub struct IntentDeactivated {
    pub owner: Pubkey,
    pub intent_id: [u8; 32],
}

// Custom errors for validating input before it is written on-chain.
#[error_code]
pub enum FidesRegistryError {
    #[msg("constraint_type must be 0, 1, or 2")]
    InvalidConstraintType,
}
