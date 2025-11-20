import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import { StakingProject } from "../target/types/staking_project";
import {
  getOrCreateAssociatedTokenAccount,
  getAccount,
} from "@solana/spl-token";
import { getAssociatedTokenAddress } from "@solana/spl-token";
import { expect } from "chai";
import { TOKEN_PROGRAM_ID,
    ASSOCIATED_TOKEN_PROGRAM_ID,
 } from "@solana/spl-token";
 import { mintTo } from "@solana/spl-token";

 describe("staking project", () => {
  const provider = anchor.AnchorProvider.env();
  console.log("Wallet public key:", provider.wallet.publicKey.toBase58());
  anchor.setProvider(provider);

  const program = anchor.workspace.StakingProject as Program<StakingProject>;

  const STAKE_TOKEN_ADDRESS = new PublicKey("B31SZ6gV4VJxD3M1w23VvuGJC9yMvQjUwzJCgCKA5UNf");
  const REWARD_TOKEN_ADDRESS= new PublicKey("9zifNqqtyVhpXVbdo5XVSgf992BjdiRobV5w87dVzoQB");

  
  const PROGRAM_ID = new PublicKey("6V3qb5dqyRexjWk357dvPEf1RFisYJVBnURTVCdS1VD6");  let stakeAtaAuthority: PublicKey;
  let stakingPoolPDA: PublicKey;
  let stakingPoolAccount: PublicKey;

before(async()=>{
    
    const [mintAuthorityPDA]=PublicKey.findProgramAddressSync(
      [Buffer.from("mint-authority")],
      program.programId
    );

    const [mintAuthorityRewardsPDA]=PublicKey.findProgramAddressSync(
        [Buffer.from("mint-authority_reward")],
        program.programId
    );

     [stakingPoolPDA]=PublicKey.findProgramAddressSync(
        [Buffer.from("staking-pool")],
        program.programId
    );
   

     [stakeAtaAuthority]=PublicKey.findProgramAddressSync(
        [Buffer.from("stake-authority")],
        program.programId
    );
   

    const stakingPoolAccountInfo=await getOrCreateAssociatedTokenAccount(
        provider.connection,
        provider.wallet.payer,
        STAKE_TOKEN_ADDRESS,
        stakeAtaAuthority,
        true
    );
    stakingPoolAccount=stakingPoolAccountInfo.address;
    console.log("staking poolAccount:",stakingPoolAccount);
})

it("initialize staking program",async()=>{
    const tx=await program.methods
    .initializeStakePool(new anchor.BN(1_000_000_000),
                         new anchor.BN(10_000_000_000),
                        new anchor.BN(10),
                    new anchor.BN(3600))
                    .accounts(
                        {
                            initializer:program.provider.publicKey,
                            stakingPool:stakingPoolPDA,
                            stakingPoolAta:stakingPoolAccount,
                            stakeAuthority:stakeAtaAuthority,
                            rewardTokenMint:REWARD_TOKEN_ADDRESS,
                            stakeTokenMint:STAKE_TOKEN_ADDRESS,
                            tokenProgram:TOKEN_PROGRAM_ID,
                            systemProgram: SystemProgram.programId,
                            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID, 
                            rent:anchor.web3.SYSVAR_RENT_PUBKEY,
                        }as any
                    ).rpc();
    console.log("✅ Initlized staking program tx:",tx);
    const stakingPoolData=await program.account.stakingPool.fetch(stakingPoolPDA);
    console.log("staking pool created with..");
     console.log("- Min amount:", stakingPoolData.minAmount.toString());
    console.log("- Max amount:", stakingPoolData.maxAmount.toString());
    console.log("- Reward rate:", stakingPoolData.rewardRate.toString());
    console.log("- Total staked:", stakingPoolData.totalStaked.toString());
})
 })