use anchor_lang::prelude::*;

pub mod minting;
pub mod staking;

pub use minting::*;
pub use staking::*;

declare_id!("6V3qb5dqyRexjWk357dvPEf1RFisYJVBnURTVCdS1VD6");

#[program]
pub mod staking_project {
    use super::*;

    pub fn initialize_mint(ctx: Context<InitializeMint>) -> Result<()> {
    minting::initialize_mint(ctx)
    }

    pub fn mint_to_user(ctx:Context<MintToUser>,amount:u64)->Result<()>{
     minting::mint_to_user(ctx,amount)
    }

    pub fn initialize_rewards_mint(ctx:Context<InitializeRewardsMint>)-> Result<()>{
        staking::initialize_rewards_mint(ctx)
    }

    pub fn mint_to_rewards_pool(ctx:Context<MintToRewardsPool>,amount:u64)-> Result<()>{
        staking::mint_to_rewards_pool(ctx,amount)
    }

    pub fn initialize_stake_pool(ctx:Context<InitializeStakePool>,
                                min_amount:u64,
                                max_amount:u64,
                                reward_rate:u64,
                                stake_duration_seconds:u64)->Result<()>{
        staking::initialize_stake_pool(ctx,min_amount,max_amount,reward_rate,stake_duration_seconds)

     }
}

