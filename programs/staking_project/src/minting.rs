use anchor_lang::prelude::*;
use anchor_spl::token::{self,Mint,Token,TokenAccount,MintTo};

    pub fn initialize_mint(_ctx:Context<InitializeMint>)->Result<()>{
        Ok(())
    }

    pub fn mint_to_user(ctx:Context<MintToUser>,amount:u64)->Result<()>{
        let seeds:&[&[u8]]=&[b"mint-authority",&[ctx.bumps.mint_authority]];
        let signer=&[&seeds[..]];

        token::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo{
                    mint:ctx.accounts.mint.to_account_info(),
                    to:ctx.accounts.user_ata.to_account_info(),
                    authority:ctx.accounts.mint_authority.to_account_info(),
                    },
                    signer,
            ),
            amount,
        )?;
        Ok(())
    }


#[derive(Accounts)]
pub struct InitializeMint<'info>{
    #[account(
        init,
        payer=payer,
        mint::decimals=9,
        mint::authority=mint_authority,
        mint::freeze_authority=mint_authority
    )]
    pub mint:Account<'info,Mint>,

    #[account(
        seeds=[b"mint-authority"],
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
pub struct MintToUser<'info>{
    #[account(mut)]
    pub mint:Account<'info,Mint>,
      
      /// CHECK: PDA authority for mint. It is validated via `seeds` + `bump`.
    #[account(
        seeds=[b"mint-authority"],
        bump
    )]
    pub mint_authority:AccountInfo<'info>,

    #[account(mut )]
    pub user_ata:Account<'info,TokenAccount>,
    pub token_program:Program<'info,Token>,
    
}