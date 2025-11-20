import * as anchor from "@coral-xyz/anchor";
import { Program ,BN} from "@coral-xyz/anchor";
import { PublicKey, Keypair,SystemProgram } from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountInstruction,
} from "@solana/spl-token";
import { getAssociatedTokenAddress } from "@solana/spl-token";

import { StakingProject } from "../target/types/staking_project";

const provider =anchor.AnchorProvider.env();
console.log("Wallet public key: ", provider.wallet.publicKey.toBase58());
anchor.setProvider(provider);

const program=anchor.workspace.StakingProject as Program<StakingProject>;
async function main(){
  const mintKeyPair=Keypair.generate();

const [mintAuthorityRewardsPDA]=PublicKey.findProgramAddressSync(
  [Buffer.from("mint-authority_reward")],
  program.programId
);

console.log("mint:",mintKeyPair.publicKey.toBase58());
console.log("Mint authority:",mintAuthorityRewardsPDA.toBase58());

//Intialize mint
const tx1=await program.methods
.initializeRewardsMint()
.accounts({
  mint:mintKeyPair.publicKey,
  mintAuthority:mintAuthorityRewardsPDA,
  payer:provider.wallet.publicKey,
  systemProgram:SystemProgram.programId,
  tokenProgram:TOKEN_PROGRAM_ID,
  rent:anchor.web3.SYSVAR_RENT_PUBKEY,
}as any)
.signers([mintKeyPair])
.rpc();

console.log("Mint intialized for rewards:",tx1);
//Mint intialized for rewards: 3aFHkGZAjeKz2PEQu1pZSdYSMvUkyvEAPLLa1evZGY4egSjSxJFEmfyy8Vg6sYWogTkAb8om4J7fnWiyHAqbbm1m
const amount=new BN(10000 * 10**9);//10000 tokens

  const rewardPoolATA=await getAssociatedTokenAddress(
    mintKeyPair.publicKey,
    mintAuthorityRewardsPDA,
    true,
    TOKEN_PROGRAM_ID,
    ASSOCIATED_TOKEN_PROGRAM_ID
  );
  console.log("rewardPoolata:",rewardPoolATA.toBase58());

// Check if it exists
// const ataInfo = await provider.connection.getAccountInfo(userATA);

  // Add instruction to create ATA
  const createAtaIx = createAssociatedTokenAccountInstruction(
    provider.wallet.publicKey, // payer
    rewardPoolATA, // ATA address to create
    mintAuthorityRewardsPDA,// owner of the ATA (PDA in your case)
    mintKeyPair.publicKey
  );

  const tx = new anchor.web3.Transaction().add(createAtaIx);
  const sig=await provider.sendAndConfirm(tx);
  console.log("reward pool ata created",sig);


  //mint to user 
   console.log(`Minting to ${rewardPoolATA.toBase58()}...`);
  try{
     const tx2=await program.methods
  .mintToRewardsPool(amount)
  .accounts(
    {
      mint:mintKeyPair.publicKey,
      mintAuthority:mintAuthorityRewardsPDA,
      rewardsPoolAta:rewardPoolATA,
      payer:provider.wallet.publicKey,
      systemProgram:SystemProgram.programId,
      tokenProgram:TOKEN_PROGRAM_ID,
     associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID, 
    }as any )
    .rpc()
    console.log(`Minted tokens to ${rewardPoolATA.toBase58()}, tx: ${tx2}`);
  }catch(error){
    console.error(`Failed to mint to ${rewardPoolATA.toBase58()}:`, error);
  }
 
 
 
}




main().catch((error)=>{
  console.error("script failed",error);
  process.exit(1);
});

//user-tokenAddress=B31SZ6gV4VJxD3M1w23VvuGJC9yMvQjUwzJCgCKA5UNf
/*
Wallet public key:  AMEf4iy6kCQoGBwm4texqP1xuB9V13wETQ6HCpMkWC5
mint: 9zifNqqtyVhpXVbdo5XVSgf992BjdiRobV5w87dVzoQB
Mint authority: GWHtYCHukM4e6JcTVSLvkxzMYewMWf8gFtykAWXudDsi
Mint intialized for rewards: hbzYwsekpqJ9YvEaMUi31d7twWaBkC3qWPRQe9v32wnBc73m83YgKCNAPdgszQbYJLzU7WCsaQUDAHPpT1YiVMy
rewardPoolata: 35tb8gLfC7xkRNkfmGsfY16XWc8CHNVUEs14ST3sB2jm
reward pool ata created 5UgKd94KMN33o7UjEwLMFZGvHtyCny7tegrAvpowhbFNxrUU3rZshYMG2P8cG97HPVzDe5wxWzpZQVcmZ6AXzs6p
Minting to 35tb8gLfC7xkRNkfmGsfY16XWc8CHNVUEs14ST3sB2jm...
Minted tokens to 35tb8gLfC7xkRNkfmGsfY16XWc8CHNVUEs14ST3sB2jm, tx: 4cDaMMgC76EnJiEghsJT7fna91ejMPo3Cg38n1RUd6V3o6d4hGJBhQcEy8AHxrf3FsjdTKqQYnAaPEBJcLy2M1tJ
*/

