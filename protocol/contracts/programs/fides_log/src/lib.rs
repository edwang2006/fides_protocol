use anchor_lang::prelude::*;

declare_id!("DndWiSHXwnznUW4oTYf1vAvHkpTkzcTccJSc4RjPPsYz");

// Account size for the BehaviorLog PDA, including the 8-byte Anchor discriminator.
const BEHAVIOR_LOG_SPACE: usize = 8 + 32 + 32 + 32 + 4 + 4 + 8 + 8 + 8 + 1;

#[program]
pub mod fides_log {
    use super::*;

    // Stores an off-chain generated behavioral summary window as an on-chain log entry.
    pub fn submit_log(
        ctx: Context<SubmitLog>,
        agent_id: [u8; 32],
        summary_hash: [u8; 32],
        operation_count: u32,
        violation_count: u32,
        window_start: i64,
        window_end: i64,
    ) -> Result<()> {
        require!(window_end > window_start, FidesLogError::InvalidTimeWindow);

        let now = Clock::get()?.unix_timestamp;
        let log = &mut ctx.accounts.log;

        log.owner = ctx.accounts.owner.key();
        log.agent_id = agent_id;
        log.summary_hash = summary_hash;
        log.operation_count = operation_count;
        log.violation_count = violation_count;
        log.window_start = window_start;
        log.window_end = window_end;
        log.timestamp = now;
        log.bump = ctx.bumps.log;

        emit!(LogSubmitted {
            owner: log.owner,
            agent_id: log.agent_id,
            operation_count: log.operation_count,
            violation_count: log.violation_count,
            window_start: log.window_start,
            window_end: log.window_end,
            timestamp: log.timestamp,
        });

        Ok(())
    }

    // Closes a previously stored behavior log and returns rent to the owner.
    pub fn close_log(ctx: Context<CloseLog>) -> Result<()> {
        emit!(BehaviorLogClosed {
            owner: ctx.accounts.owner.key(),
            window_start: ctx.accounts.log.window_start,
        });

        Ok(())
    }
}

// PDA account that stores metadata for a behavior-summary window.
#[account]
pub struct BehaviorLog {
    pub owner: Pubkey,
    pub agent_id: [u8; 32],
    pub summary_hash: [u8; 32],
    pub operation_count: u32,
    pub violation_count: u32,
    pub window_start: i64,
    pub window_end: i64,
    pub timestamp: i64,
    pub bump: u8,
}

// Accounts for creating a new behavior log PDA for a time window.
#[derive(Accounts)]
#[instruction(window_start: i64)]
pub struct SubmitLog<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = BEHAVIOR_LOG_SPACE,
        seeds = [b"log", owner.key().as_ref(), window_start.to_le_bytes().as_ref()],
        bump
    )]
    pub log: Account<'info, BehaviorLog>,
    pub system_program: Program<'info, System>,
}

// Accounts for closing an existing behavior log PDA owned by the signer.
#[derive(Accounts)]
pub struct CloseLog<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        close = owner,
        has_one = owner,
        seeds = [b"log", owner.key().as_ref(), log.window_start.to_le_bytes().as_ref()],
        bump = log.bump
    )]
    pub log: Account<'info, BehaviorLog>,
}

// Event emitted when a new behavior log is submitted.
#[event]
pub struct LogSubmitted {
    pub owner: Pubkey,
    pub agent_id: [u8; 32],
    pub operation_count: u32,
    pub violation_count: u32,
    pub window_start: i64,
    pub window_end: i64,
    pub timestamp: i64,
}

// Event emitted when a behavior log account is closed.
#[event]
pub struct BehaviorLogClosed {
    pub owner: Pubkey,
    pub window_start: i64,
}

// Custom errors for invalid behavior log metadata.
#[error_code]
pub enum FidesLogError {
    #[msg("window_end must be greater than window_start")]
    InvalidTimeWindow,
}
