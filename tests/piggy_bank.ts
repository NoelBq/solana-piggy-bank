import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PiggyBank } from "../target/types/piggy_bank";
import { expect } from "chai";
import {
  SystemProgram,
  PublicKey,
  LAMPORTS_PER_SOL,
} from "@solana/web3.js";

describe("piggy_bank", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.PiggyBank as Program<PiggyBank>;
  const user = provider.wallet;

  const goalAmount = new anchor.BN(1 * LAMPORTS_PER_SOL);
  const unlockTimestamp = new anchor.BN(Math.floor(Date.now() / 1000) + 60 * 60); // 1 hour from now

  let piggyBankPda: PublicKey;
  let vaultPda: PublicKey;

  before(async () => {
    [piggyBankPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("piggy"), user.publicKey.toBuffer()],
      program.programId
    );

    [vaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), user.publicKey.toBuffer()],
      program.programId
    );
  });

  it("initializes a piggy bank", async () => {
    await program.methods
      .initialize(goalAmount, unlockTimestamp)
      .accounts({
        user: user.publicKey,
        piggyBank: piggyBankPda,
        vault: vaultPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const account = await program.account.piggyBank.fetch(piggyBankPda);
    expect(account.owner.toBase58()).to.equal(user.publicKey.toBase58());
    expect(account.goalAmount.toNumber()).to.equal(goalAmount.toNumber());
    expect(account.savedAmount.toNumber()).to.equal(0);
    expect(account.unlockTimestamp.toNumber()).to.equal(unlockTimestamp.toNumber());
  });

  it("deposits SOL into the vault", async () => {
    const depositAmount = new anchor.BN(0.5 * LAMPORTS_PER_SOL);

    const vaultBalanceBefore = await provider.connection.getBalance(vaultPda);

    await program.methods
      .deposit(depositAmount)
      .accounts({
        user: user.publicKey,
        piggyBank: piggyBankPda,
        vault: vaultPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const account = await program.account.piggyBank.fetch(piggyBankPda);
    expect(account.savedAmount.toNumber()).to.equal(depositAmount.toNumber());

    const vaultBalanceAfter = await provider.connection.getBalance(vaultPda);
    expect(vaultBalanceAfter - vaultBalanceBefore).to.equal(depositAmount.toNumber());
  });

  it("fails to withdraw before conditions are met", async () => {
    try {
      await program.methods
        .withdraw()
        .accounts({
          user: user.publicKey,
          piggyBank: piggyBankPda,
          vault: vaultPda,
          systemProgram: SystemProgram.programId,
        })
        .rpc();
      expect.fail("Should have thrown an error");
    } catch (err) {
      expect(err.toString()).to.include("WithdrawConditionsNotMet");
    }
  });

  it("deposits more SOL to reach the goal", async () => {
    const depositAmount = new anchor.BN(0.5 * LAMPORTS_PER_SOL);

    await program.methods
      .deposit(depositAmount)
      .accounts({
        user: user.publicKey,
        piggyBank: piggyBankPda,
        vault: vaultPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const account = await program.account.piggyBank.fetch(piggyBankPda);
    expect(account.savedAmount.toNumber()).to.equal(1 * LAMPORTS_PER_SOL);
  });

  it("withdraws SOL after reaching the goal", async () => {
    const userBalanceBefore = await provider.connection.getBalance(user.publicKey);

    await program.methods
      .withdraw()
      .accounts({
        user: user.publicKey,
        piggyBank: piggyBankPda,
        vault: vaultPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const account = await program.account.piggyBank.fetch(piggyBankPda);
    expect(account.savedAmount.toNumber()).to.equal(0);

    const userBalanceAfter = await provider.connection.getBalance(user.publicKey);
    expect(userBalanceAfter).to.be.greaterThan(userBalanceBefore);
  });

  it("closes the piggy bank account", async () => {
    await program.methods
      .close()
      .accounts({
        user: user.publicKey,
        piggyBank: piggyBankPda,
      })
      .rpc();

    const account = await provider.connection.getAccountInfo(piggyBankPda);
    expect(account).to.be.null;
  });
});
