use std::env::current_exe;

use anchor_lang::{prelude::*};
use anchor_spl::{associated_token::AssociatedToken, token::{self, Mint, MintTo, Token, TokenAccount}};
use anchor_lang::solana_program::clock::Clock;
use anchor_spl::token::{Transfer,transfer};

use crate::staking;


const MAX_STAKES_PER_USER:usize=50;
pub fn initialize_rewards_mint(_ctx:Context<InitializeRewardsMint>)->Result<()>{
    Ok(())
}

pub fn mint_to_rewards_pool(ctx:Context<MintToRewardsPool>,amount:u64)->Result<()>{
    let seeds:&[&[u8]]=&[b"mint-authority_reward",&[ctx.bumps.mint_authority]];
    let signer=&[&seeds[..]];

    token::mint_to(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(), 
        MintTo { 
            mint: ctx.accounts.mint.to_account_info(), 
            to: ctx.accounts.rewards_pool_ata.to_account_info(),
             authority: ctx.accounts.mint_authority.to_account_info() 
            },
            signer,
      ),
   amount,
 )?;
    Ok(()) 
}

pub fn initialize_stake_pool(ctx:Context<InitializeStakePool>,
                            minAmount:u64,
                            maxAmount:u64,
                            rewardRate:u64,
                            stakeDurationSeconds:u64)->Result<()>{

    let clock=Clock::get()?;
    let current_time:u64=clock.unix_timestamp as u64;
    let stakingPool=&mut ctx.accounts.staking_pool;


    require!(minAmount>0,StakingError::InvalidMinAmount);
    require!(maxAmount>=minAmount,StakingError::InvalidMaxAmount);
    require!(rewardRate>0,StakingError::InvalidRewardRate);

     
    
    stakingPool.stake_token=ctx.accounts.stake_token_mint.key();
     stakingPool.reward_token=ctx.accounts.reward_token_mint.key();
    stakingPool.min_amount=minAmount;
    stakingPool.max_amount=maxAmount;
    stakingPool.stake_duration_seconds=stakeDurationSeconds;
    stakingPool.reward_rate=rewardRate;
    stakingPool.authority=ctx.accounts.stake_authority.key();
    stakingPool.stake_vault=ctx.accounts.staking_pool_ata.key();
    stakingPool.reward_valut=ctx.accounts.reward_pool_ata.key();
    stakingPool.total_rewards_deposited=ctx.accounts.reward_pool_ata.amount;
    stakingPool.total_rewards_claimed=0;
    stakingPool.total_staked=0;
    stakingPool.last_reward_update=current_time;    
    stakingPool.pool_creation_time=current_time;    
    stakingPool.is_paused= false;            
    stakingPool.bump=ctx.bumps.staking_pool;
  
    Ok(())
}

pub fn stake(ctx:Context<Stake>,amount:u64)->Result<()>{
    let clock=Clock::get()?;
    let currentTime:u64=clock.unix_timestamp as u64;
    let stakingPool=&mut ctx.accounts.staking_pool;
    let user_stake_account=&mut ctx.accounts.user_stack_account;
    require!(amount>stakingPool.min_amount&&amount<stakingPool.max_amount,
        StakingError::InvalidAmount);

    let cpi_accounts=Transfer{
        from:ctx.accounts.user_token_account.to_account_info(),
        to:ctx.accounts.staking_pool_ata.to_account_info(),
        authority:ctx.accounts.user.to_account_info(),
    };

    let cpi_program=ctx.accounts.token_program.to_account_info();

    let cpi_ctx=CpiContext::new(cpi_program, cpi_accounts);
    transfer(cpi_ctx,amount)?;

    if user_stake_account.user==Pubkey::default(){
     user_stake_account.user=ctx.accounts.user.key();
    user_stake_account.bump=ctx.bumps.user_stack_account;

    }

    let new_stake=StakeEntry{
        amount,
        staked_at:currentTime,
        lock_duration:stakingPool.stake_duration_seconds,
        last_claimed_reward:currentTime,
        accumulated_reward:0,
    };

    user_stake_account.stakes.push(new_stake);

    stakingPool.total_staked+=amount;
    stakingPool.last_reward_update=currentTime;
    // stakingPool.stake_vault+=amount;
  

    Ok(())
}

pub fn unstake(ctx:Context<Unstake>,amount:u64)->Result<()>{
    let clock=Clock::get()?;
    let currentTime=clock.unix_timestamp as u64;
    let staking_pool=&mut ctx.accounts.staking_pool;
    let user_stake_account=&mut ctx.accounts.user_stake_account;
    let user_reward_ata=&ctx.accounts.user_reward_ata;
    msg!("user reward ata address:{}",user_reward_ata.key());
    msg!("user ATA mint: {}", user_reward_ata.mint);
    msg!("user ATA owner: {}", user_reward_ata.owner);
    msg!("user ATA balance: {}", user_reward_ata.amount);
    msg!("reward mint: {}",staking_pool.reward_token);
   
    let mut remaining_to_unstake=amount;
    let mut total_rewards=0u64;
    let mut i=0;

    while i<user_stake_account.stakes.len() && remaining_to_unstake > 0{
        let stake=&mut user_stake_account.stakes[i];

        if stake.is_eligible_to_unstake(currentTime){
            let time_elapsed =currentTime.checked_sub(stake.last_claimed_reward).unwrap_or(0);
            let pending_rewards=calculate_rewards(stake.amount, staking_pool.reward_rate, time_elapsed);
            stake.accumulated_reward+=pending_rewards;
            total_rewards+=stake.accumulated_reward;

            if stake.amount<=remaining_to_unstake{
                //full unstake this entry
                remaining_to_unstake-=stake.amount;
                staking_pool.total_staked-=stake.amount;
                user_stake_account.stakes.remove(i);
            } else{
                stake.amount-=remaining_to_unstake;
                staking_pool.total_staked-=remaining_to_unstake;

                //proportionally reduce accumulated rewards
                let reward_proportion=(stake.amount*10000)/ (stake.amount+remaining_to_unstake);
                let remaining_rewards=(stake.accumulated_reward*reward_proportion)/10000;
                total_rewards-=remaining_rewards;
                stake.accumulated_reward=remaining_rewards;

                remaining_to_unstake=0;
                i+=1;

            }

        }else{
                i+=1;
            }

    } 

    require!(remaining_to_unstake==0,StakingError::InsufficientEligibleStake);

    let signer_seeds:&[&[u8]]=&[b"stake-authority",&[ctx.bumps.stake_authority]];
    let signer=&[&signer_seeds[..]];

    let cpi_accounts=Transfer{
        from:ctx.accounts.staking_pool_ata.to_account_info(),
        to:ctx.accounts.user_token_account.to_account_info(),
        authority:ctx.accounts.stake_authority.to_account_info(),
    };

    let cpi_program=ctx.accounts.token_program.to_account_info();

    let cpi_ctx=CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);
    transfer(cpi_ctx, amount)?;

    if total_rewards>0{
        let reward_cpi_accounts=Transfer{
            from:ctx.accounts.reward_pool_ata.to_account_info(),
            to:ctx.accounts.user_reward_ata.to_account_info(),
            authority:ctx.accounts.reward_authority.to_account_info(),
        };

        let reward_signer_seeds:&[&[u8]]=&[b"mint-authority_rewards",&[ctx.bumps.reward_authority]];
        let reward_signer=&[&reward_signer_seeds[..]];

        let reward_cpi_ctx=CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(), 
            reward_cpi_accounts, 
            reward_signer);
            transfer(reward_cpi_ctx,total_rewards)?;

            staking_pool.total_rewards_claimed+=total_rewards;

    }

    Ok(())


}

//New function to unstake all eligible tokens
pub fn unstake_all(ctx:Context<Unstake>)->Result<()>{
    let clock=Clock::get()?;
    let current_time=clock.unix_timestamp as u64;
    let staking_pool=&mut ctx.accounts.staking_pool;
    let user_stake_account=&mut ctx.accounts.user_stake_account;

    require!(user_stake_account.get_total_staked_amount()>0,StakingError::NothingToUnstake);
    require!(ctx.accounts.reward_pool_ata.amount>0,StakingError::InsufficientRewardToken);

    let mut total_rewards=0u64;
    let mut total_unstake_amount=0u64;
    let mut i=0;

    while i<user_stake_account.stakes.len() {
        let stake =&mut user_stake_account.stakes[i];

        if stake.is_eligible_to_unstake(current_time){
            let time_elapsed=current_time.checked_sub(stake.last_claimed_reward).unwrap_or(0);
            let pending_rewards=calculate_rewards(stake.amount, staking_pool.reward_rate, time_elapsed);
            stake.accumulated_reward+=pending_rewards;
            total_rewards+=stake.accumulated_reward;

            total_unstake_amount+=stake.amount;
            staking_pool.total_staked-=stake.amount;

            user_stake_account.stakes.remove(i);

        }else{
            i+=1;
        }

    }

    require!(total_unstake_amount>0,StakingError::NoEligibleStakes);

    Ok(())

}


pub fn calculate_rewards(staked_amount:u64,rate:u64,time_elapsed:u64)->u64{
    //rate would be 10000(2 decimla for precision)
    /*
    10.5=1050
    9.5=9500
    time elapsed in seconds 
    */ 
    (staked_amount*rate*time_elapsed)/(10000*31536000)
}

#[derive(Accounts)]
pub struct InitializeRewardsMint<'info>{
    #[account(
        init,
        payer=payer,
        mint::decimals=9,
        mint::authority=mint_authority,
        mint::freeze_authority=mint_authority
    )]
    pub mint:Account<'info,Mint>,

    #[account(
        seeds=[b"mint-authority_reward"],
        bump
    )]
     /// CHECK: This is a PDA that will be used as the mint authority.
    pub mint_authority:AccountInfo<'info>,

    #[account(mut)]
    pub payer:Signer<'info>,
    pub system_program:Program<'info,System>,
    pub token_program:Program<'info,Token>,
    pub rent:Sysvar<'info,Rent>,
}

#[derive(Accounts)]
pub struct MintToRewardsPool<'info>{
    #[account(mut)]
    pub mint:Account<'info,Mint>,
      
      /// CHECK: PDA authority for mint. It is validated via `seeds` + `bump`.
    #[account(
        seeds=[b"mint-authority_reward"],
        bump
    )]
    pub mint_authority:AccountInfo<'info>,

    #[account(mut )]
    pub rewards_pool_ata:Account<'info,TokenAccount>,
    pub token_program:Program<'info,Token>,
    
}


#[derive(Accounts)]
pub struct InitializeStakePool<'info>{
    #[account(mut)]
    pub initializer:Signer<'info>,

    #[account(
        init,
        payer=initializer,
        space=8+StakingPool::INIT_SPACE,
        seeds=[b"staking-pool"],
        bump

    )]
    pub staking_pool: Account<'info, StakingPool>,

     
    #[account(  
        init_if_needed,
        payer=initializer,
        associated_token::mint=stake_token_mint,
        associated_token::authority=stake_authority,
    )]
     pub staking_pool_ata:Account<'info,TokenAccount>,

     #[account(
        mut,
        associated_token::mint=reward_token_mint,
        associated_token::authority=reward_authority,
     )]
     pub reward_pool_ata:Account<'info,TokenAccount>,

      #[account(
        seeds=[b"stake-authority"],
        bump
      )]
          /// CHECK: PDA authority for stake vault
      pub stake_authority:AccountInfo<'info>,

      #[account(
        seeds=[b"mint-authority_reward"],
        bump
      )]
      pub reward_authority:AccountInfo<'info>,

      #[account()]
      pub reward_token_mint:Account<'info,Mint>,

    #[account()]
    pub stake_token_mint:Account<'info,Mint>,
    pub token_program:Program<'info,Token>,
    pub system_program:Program<'info,System>,
     pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent:Sysvar<'info,Rent>


}

#[derive(Accounts)]
pub struct Stake<'info>{
    //signer who gonna sign the transaction
    #[account(mut)]
  pub user:Signer<'info>,

  //staking-pool account for update data of pool
  #[account(mut,
            seeds=[b"staking-pool"],
            bump=staking_pool.bump,
)]
  pub staking_pool:Account<'info,StakingPool>,

  //user stake account to update and store user specific data
  #[account(
    init_if_needed,
    payer=user,
    space=8+UserStakeAccount::INIT_SPACE,
    seeds=[b"user-stake-account",user.key().as_ref()],
    bump
  )]
  pub user_stack_account:Account<'info,UserStakeAccount>,

  //user token account to transfer token to stake
  #[account(
    mut,
    associated_token::mint=staking_pool.stake_token,
    associated_token::authority=user
  )]
  pub user_token_account:Account<'info,TokenAccount>,

  // stake account for store token transfered by user to stake
  #[account(
        mut,
        address = staking_pool.stake_vault
    )]
    pub stake_vault: Account<'info, TokenAccount>,

     #[account(
        mut,
        associated_token::mint=stake_token_mint,
        associated_token::authority=stake_authority,
      )]
      pub staking_pool_ata:Account<'info,TokenAccount>,


      #[account(
        seeds=[b"stake-authority"],
        bump
      )]
          /// CHECK: PDA authority for stake vault
      pub stake_authority:AccountInfo<'info>,

        #[account()]
    pub stake_token_mint:Account<'info,Mint>,

    // Programs needed
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
  

}

#[derive(Accounts)]
pub struct Unstake<'info>{
    //signer who gonna sign the transaction
    #[account(mut)]
  pub user:Signer<'info>,

  //staking-pool account for update data of pool
  #[account(mut,
            seeds=[b"staking-pool"],
            bump=staking_pool.bump,
)]
  pub staking_pool:Account<'info,StakingPool>,

  //user stake account to update and store user specific data
  #[account(
    init_if_needed,
    payer=user,
    space=8+UserStakeAccount::INIT_SPACE,
    seeds=[b"user-stake-account",user.key().as_ref()],
    bump
  )]
  pub user_stake_account:Account<'info,UserStakeAccount>,

    #[account(
        init_if_needed,
        payer=user,
        associated_token::mint=reward_token_mint,
        associated_token::authority=user,
    )]
    pub user_reward_ata:Account<'info,TokenAccount>,

    #[account(
        mut,
        associated_token::mint=reward_token_mint,
        associated_token::authority=reward_authority,
     )]
     pub reward_pool_ata:Account<'info,TokenAccount>,


     #[account(
        seeds=[b"mint-authority_reward"],
        bump
      )]
      pub reward_authority:AccountInfo<'info>,

      #[account(
        mut,
        associated_token::mint=stake_token_mint,
        associated_token::authority=stake_authority,
      )]
      pub staking_pool_ata:Account<'info,TokenAccount>,


      #[account(
        seeds=[b"stake-authority"],
        bump
      )]
          /// CHECK: PDA authority for stake vault
      pub stake_authority:AccountInfo<'info>,

        #[account()]
    pub stake_token_mint:Account<'info,Mint>,
  //user token account to transfer token from stake
  #[account(
    mut,
    associated_token::mint=staking_pool.stake_token,
    associated_token::authority=user
  )]
  pub user_token_account:Account<'info,TokenAccount>,

  // stake account for store token transfered from  stake to user
  #[account(
        mut,
        address = staking_pool.stake_vault
    )]
    pub stake_vault: Account<'info, TokenAccount>,


#[account(
    mut,
    address=staking_pool.reward_valut
)]  
    pub reward_vault:Account<'info,TokenAccount>,

    #[account(
        constraint = reward_token_mint.key() == staking_pool.reward_token
          @ StakingError::InvalidRewardMint
    )]
    pub reward_token_mint:Account<'info,Mint>,
     pub associated_token_program: Program<'info, AssociatedToken>,
    // Programs needed
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
  

}


#[account]
#[derive(InitSpace)]
pub struct StakingPool{
    pub stake_token:Pubkey,
    pub reward_token:Pubkey,
    pub min_amount:u64,
    pub max_amount:u64,
    pub stake_duration_seconds:u64,
    pub reward_rate:u64,
    pub authority:Pubkey,
    pub reward_valut:Pubkey,
     pub total_rewards_deposited: u64,  // Total rewards ever added
    pub total_rewards_claimed: u64,
    pub stake_vault:Pubkey,
    pub total_staked:u64,
    pub last_reward_update: u64,    
    pub pool_creation_time: u64,    
    pub is_paused: bool,            
    pub bump: u8,     
}

#[derive(Clone,InitSpace,AnchorDeserialize,AnchorSerialize)]
pub struct StakeEntry{
    pub amount:u64,
    pub staked_at:u64,
    pub last_claimed_reward:u64,
    pub lock_duration:u64,
    pub accumulated_reward:u64,
}
impl StakeEntry{
    pub fn is_eligible_to_unstake(&self,current_time:u64)->bool{
        current_time>=self.staked_at+self.lock_duration
    }
}

#[account]
#[derive(InitSpace)]
pub struct UserStakeAccount{
    pub user:Pubkey,
    #[max_len(50)]
    pub stakes:Vec<StakeEntry>,
    pub bump:u8

}
impl UserStakeAccount{
    pub fn get_total_staked_amount(&self)->u64{
        self.stakes.iter()
                    .map(|stake| stake.amount)
                    .sum()
    }

    pub fn get_eligible_unstake_amount(&self,current_time:u64)->u64{
        self.stakes.iter()
                    .filter(|stake| stake.is_eligible_to_unstake(current_time))
                    .map(|stake| stake.amount)
                    .sum()
    }

     pub fn get_total_accumulated_rewards(&self)->u64{
        self.stakes.iter()
                    .map(|stake| stake.accumulated_reward)
                    .sum()
    }
}


#[error_code]
pub enum StakingError{
    #[msg("minimum amount can't be 0")]
    InvalidMinAmount,

    #[msg("Maximum amount can't be less than minimum amount")]
    InvalidMaxAmount,

    #[msg("Reward rate can't be 0")]
    InvalidRewardRate,

    #[msg("Amount should be between minimum and maximum amount")]
    InvalidAmount,

    #[msg("invalid reward mint address provided")]
    InvalidRewardMint,

    #[msg("No amount to unstake")]
    NothingToUnstake,

    #[msg("you can't unstake now")]
    TimeConstraints,

    #[msg("Insufficient reward token in reward pool")]
    InsufficientRewardToken,

    #[msg("Insufficient eligible stake token")]
    InsufficientEligibleStake,

    #[msg("No eligible token to unstake")]
    NoEligibleStakes,
}













