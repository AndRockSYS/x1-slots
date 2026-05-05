import * as anchor from "@coral-xyz/anchor";
import { web3, Program } from "@coral-xyz/anchor";
import { assert } from "chai";

import { X1Slots } from "../target/types/x1_slots";
import { waitForPlayerUpdate } from "./helpers";

describe("x1-slots", () => {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);

    const providerEphemeralRollup = new anchor.AnchorProvider(
        new anchor.web3.Connection(
        process.env.EPHEMERAL_PROVIDER_ENDPOINT ||
            "https://devnet-as.magicblock.app/",
        {
            wsEndpoint:
            process.env.EPHEMERAL_WS_ENDPOINT || "wss://devnet-as.magicblock.app/",
        },
        ),
        anchor.Wallet.local(),
    );

    const program = anchor.workspace.X1Slots as Program<X1Slots>;
    const ephemeralProgram = new Program(program.idl, providerEphemeralRollup);

    const PLAYER = "x1_slots_player";
    const HOUSE = "x1_slots_house";

    const payerSigner = anchor.Wallet.local().payer;
    const payerPubkey = payerSigner.publicKey;
    const depositAmount = new anchor.BN(0.001 * 1_000_000_000);

    it("Initializes admin account", async () => {
        await program.methods
            .initializeHouse()
            .accounts({ payer: payerPubkey })
            .rpc({ commitment: "confirmed" });

        const [reviewPda] = web3.PublicKey.findProgramAddressSync(
            [Buffer.from(HOUSE)],
            program.programId
        );

        const house = await program.account.house.fetch(reviewPda.toString());

        assert(house.owner.equals(payerPubkey));
    });

    it("Initializes player. Deposits and withdraws", async () => {
        await program.methods
            .initializePlayer()
            .accounts({ payer: payerPubkey })
            .rpc({ commitment: "confirmed" });

        const [reviewPda] = web3.PublicKey.findProgramAddressSync(
            [Buffer.from(PLAYER), payerPubkey.toBuffer()],
            program.programId
        );

        let account = await program.account.player.fetch(reviewPda.toString());
        assert(account.owner.equals(payerPubkey));

        await program.methods
            .deposit(depositAmount)
            .accounts({ payer: payerPubkey })
            .rpc({ commitment: "confirmed" });

        account = await program.account.player.fetch(reviewPda.toString());
        assert(account.balance.eq(depositAmount));

        await program.methods
            .withdraw(depositAmount)
            .accounts({ payer: payerPubkey })
            .rpc({ commitment: "confirmed" });

        account = await program.account.player.fetch(reviewPda.toString());
        assert(account.balance.eq(new anchor.BN(0)));
    });

    it("Deposits/Withdraws, when player account is delegated", async () => {
        const validatorKey = new web3.PublicKey("mAGicPQYBMvcYveUZA5F5UNNwyHvfYh5xkLS2Fr1mev");

        await program.methods
            .delegate()
            .accounts({
                payer: payerPubkey,
            })
            .remainingAccounts([
                { pubkey: validatorKey, isSigner: false, isWritable: false }
            ])
            .rpc({ commitment: "confirmed" });

        await new Promise((resolve) => setTimeout(resolve, 10_000));

        await ephemeralProgram.methods
            .deposit(depositAmount)
            .accounts({ payer: payerPubkey })
            .rpc({ commitment: "confirmed" });

        await ephemeralProgram.methods
            .withdraw(depositAmount)
            .accounts({ payer: payerPubkey })
            .rpc({ commitment: "confirmed" });

        await ephemeralProgram.methods
            .undelegate()
            .rpc({ commitment: "confirmed" });
    });

    it("Spins the wheel and waits for VRF callback", async () => {
        const [reviewPda] = web3.PublicKey.findProgramAddressSync(
            [Buffer.from(PLAYER), payerPubkey.toBuffer()],
            program.programId
        );

        await program.methods
            .deposit(depositAmount)
            .accounts({ payer: payerPubkey })
            .rpc({ commitment: "confirmed" });

        await program.methods.delegate().rpc({ commitment: "confirmed" });

        console.log("here");
        console.log(await program.account.player.fetch(reviewPda));

        try {
            const spinTxSig = await ephemeralProgram.methods
                .spinDelegated(depositAmount, 0)
                .accounts({ payer: payerPubkey })
                .signers([payerSigner])
                .rpc({
                    commitment: "confirmed",
                });

            console.log("Spin transaction:", spinTxSig);
        } catch (err) {
            console.log(err);
        }

        console.log(await program.account.player.fetch(reviewPda));

        const playerAccount = await waitForPlayerUpdate(
            program,
            reviewPda,
            (acc) => {
                return (
                    acc.lastBet.gt(new anchor.BN(0)) &&
                    acc.lastSeed.some((b: number) => b > 0)
                );
            }
        );

        console.log(playerAccount);

        assert(!playerAccount.balance.eq(depositAmount));
        assert(playerAccount.lastBet.eq(depositAmount));
        assert(!playerAccount.lastSeed.some((b: number) => b > 0));

        await ephemeralProgram.methods
            .undelegate()
            .rpc({ commitment: "confirmed" });
    });

    it("Distributes the winning amount and commission", async () => {});
});
