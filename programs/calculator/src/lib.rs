use anchor_lang::prelude::*;

declare_id!("GC1kkZgGBDjLqDMp2P2iBS5ZUyrVijiuYw3wTsnEUdF7");

#[program]
pub mod calculator {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
