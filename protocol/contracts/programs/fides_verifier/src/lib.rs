use anchor_lang::prelude::*;

declare_id!("DRBUAuhbynAjt1e7aFEANtTBWHTP3see8Gzu3WBUDoVk");

// Account size for the VerificationLog PDA, including the 8-byte Anchor discriminator.
const VERIFICATION_LOG_SPACE: usize = 8 + 32 + 32 + 32 + 1 + 32 + 32 + 1 + 8 + 1;

#[program]
pub mod fides_verifier {
    use super::*;

    // Stores the result of an off-chain proof verification as a tamper-evident on-chain log.
    pub fn submit_verification(
        ctx: Context<SubmitVerification>,
        operation_id: [u8; 32],
        intent_id: [u8; 32],
        verified: bool,
        proof_hash: [u8; 32],
        public_signals_hash: [u8; 32],
        circuit_type: u8,
    ) -> Result<()> {
        require!(circuit_type <= 1, FidesVerifierError::InvalidCircuitType);

        let now = Clock::get()?.unix_timestamp;
        let log = &mut ctx.accounts.log;

        log.owner = ctx.accounts.owner.key();
        log.operation_id = operation_id;
        log.intent_id = intent_id;
        log.verified = verified;
        log.proof_hash = proof_hash;
        log.public_signals_hash = public_signals_hash;
        log.circuit_type = circuit_type;
        log.timestamp = now;
        log.bump = ctx.bumps.log;

        emit!(VerificationSubmitted {
            owner: log.owner,
            operation_id: log.operation_id,
            intent_id: log.intent_id,
            verified: log.verified,
            circuit_type: log.circuit_type,
            timestamp: log.timestamp,
        });

        Ok(())
    }

    // Closes a previously created verification log and returns rent to the owner.
    pub fn close_log(ctx: Context<CloseLog>) -> Result<()> {
        emit!(LogClosed {
            owner: ctx.accounts.owner.key(),
            operation_id: ctx.accounts.log.operation_id,
        });

        Ok(())
    }
}

// PDA account that stores a durable record of an off-chain proof verification result.
#[account]
pub struct VerificationLog {
    pub owner: Pubkey,
    pub operation_id: [u8; 32],
    pub intent_id: [u8; 32],
    pub verified: bool,
    pub proof_hash: [u8; 32],
    pub public_signals_hash: [u8; 32],
    pub circuit_type: u8,
    pub timestamp: i64,
    pub bump: u8,
}

// Accounts for creating a new verification log PDA for a specific operation.
#[derive(Accounts)]
#[instruction(operation_id: [u8; 32])]
pub struct SubmitVerification<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = VERIFICATION_LOG_SPACE,
        seeds = [b"verification", owner.key().as_ref(), operation_id.as_ref()],
        bump
    )]
    pub log: Account<'info, VerificationLog>,
    pub system_program: Program<'info, System>,
}

// Accounts for closing an existing verification log PDA owned by the signer.
#[derive(Accounts)]
pub struct CloseLog<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        close = owner,
        has_one = owner,
        seeds = [b"verification", owner.key().as_ref(), log.operation_id.as_ref()],
        bump = log.bump
    )]
    pub log: Account<'info, VerificationLog>,
}

// Event emitted when a verification result is submitted to the chain.
#[event]
pub struct VerificationSubmitted {
    pub owner: Pubkey,
    pub operation_id: [u8; 32],
    pub intent_id: [u8; 32],
    pub verified: bool,
    pub circuit_type: u8,
    pub timestamp: i64,
}

// Event emitted when a verification log account is closed.
#[event]
pub struct LogClosed {
    pub owner: Pubkey,
    pub operation_id: [u8; 32],
}

// Custom errors for invalid verification metadata.
#[error_code]
pub enum FidesVerifierError {
    #[msg("circuit_type must be 0 or 1")]
    InvalidCircuitType,
}
