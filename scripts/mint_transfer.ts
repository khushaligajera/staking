import * as anchor from "@coral-xyz/anchor";
import { Program ,BN} from "@coral-xyz/anchor";
import { PublicKey, Keypair,SystemProgram } from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAssociatedTokenAddressSync,
  createMintToInstruction,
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
//GrcP1ymYgb1wh7p4WuKNfB3BS1PAKqCgeHCPgfWuHYka
//FRBKFqhR4VCibFpUtGaEtGgmvrnYLb8EjgioAhSYc4rR
//8uwjDTRE4CUX2Ywa6zeHUUBmoyrxEHxNFA9Dcpvw5SUp
const users=[
  new PublicKey("GrcP1ymYgb1wh7p4WuKNfB3BS1PAKqCgeHCPgfWuHYka"),
  new PublicKey("FRBKFqhR4VCibFpUtGaEtGgmvrnYLb8EjgioAhSYc4rR"),
  new PublicKey("8uwjDTRE4CUX2Ywa6zeHUUBmoyrxEHxNFA9Dcpvw5SUp"),
]
//Wallet public key:  AMEf4iy6kCQoGBwm4texqP1xuB9V13wETQ6HCpMkWC5
// mint: GAyvY2aeVzrxDtMe8QywVvEe6qXqmudw4WNXarKutzQA
// Mint authority: 5FPXVAaDccdM6pu7fn9jgt2gZyHFLpjuVAk6tkn2URim

const [mintAuthorityPDA]=PublicKey.findProgramAddressSync(
  [Buffer.from("mint-authority")],
  program.programId
);

console.log("mint:",mintKeyPair.publicKey.toBase58());
console.log("Mint authority:",mintAuthorityPDA.toBase58());

//Intialize mint
const tx1=await program.methods
.initializeMint()
.accounts({
  mint:mintKeyPair.publicKey,
  mintAuthority:mintAuthorityPDA,
  payer:provider.wallet.publicKey,
  systemProgram:SystemProgram.programId,
  tokenProgram:TOKEN_PROGRAM_ID,
  rent:anchor.web3.SYSVAR_RENT_PUBKEY,
}as any)
.signers([mintKeyPair])
.rpc();

console.log("Mint intialized:",tx1);
const amount=new BN(100 * 10**9);//100 tokens
for (const user of users){
  const userATA=await getAssociatedTokenAddress(
    mintKeyPair.publicKey,
    user,
    false,
    TOKEN_PROGRAM_ID,
    ASSOCIATED_TOKEN_PROGRAM_ID
  );

// Check if it exists
const ataInfo = await provider.connection.getAccountInfo(userATA);

if (!ataInfo) {
  // Add instruction to create ATA
  const createAtaIx = createAssociatedTokenAccountInstruction(
    provider.wallet.publicKey, // payer
    userATA,
    user,
    mintKeyPair.publicKey
  );

  const tx = new anchor.web3.Transaction().add(createAtaIx);
  const sig=await provider.sendAndConfirm(tx);
  console.log("user ata created",sig);
}

  //mint to user 
   console.log(`Minting to ${user.toBase58()}...`);
  try{
     const tx2=await program.methods
  .mintToUser(amount)
  .accounts(
    {
      mint:mintKeyPair.publicKey,
      mintAuthority:mintAuthorityPDA,
      userAta:userATA,
      user:user,
      payer:provider.wallet.publicKey,
      systemProgram:SystemProgram.programId,
      tokenProgram:TOKEN_PROGRAM_ID,
     associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID, 
    }as any )
    .rpc()
    console.log(`Minted tokens to ${user.toBase58()}, tx: ${tx2}`);
  }catch(error){
    console.error(`Failed to mint to ${user.toBase58()}:`, error);
  }
 
 
 
}


}

main().catch((error)=>{
  console.error("script failed",error);
  process.exit(1);
});

//user-tokenAddress=B31SZ6gV4VJxD3M1w23VvuGJC9yMvQjUwzJCgCKA5UNf




