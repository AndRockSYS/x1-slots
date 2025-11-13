import * as anchor from "@coral-xyz/anchor";
import { web3, Program } from "@coral-xyz/anchor";
import { assert } from "chai";

import { X1Slots } from "../target/types/x1_slots";
import { waitForPlayerUpdate } from "./helpers";

describe("x1-slots", () => {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);

    const program = anchor.workspace.X1Slots as Program<X1Slots>;

    const providerEphemeralRollup = new anchor.AnchorProvider(
        new anchor.web3.Connection(
            process.env.PROVIDER_ENDPOINT || "https://devnet.magicblock.app/",
            {
                wsEndpoint:
                    process.env.WS_ENDPOINT || "wss://devnet.magicblock.app/",
            }
        ),
        anchor.Wallet.local()
    );
    const ephemeralProgram = new Program(program.idl, providerEphemeralRollup);

    const PLAYER = "x1_slots_player";
    const HOUSE = "x1_slots_house";

    const payerSigner = anchor.Wallet.local().payer;
    const payerPubkey = payerSigner.publicKey;
    const depositAmount = new anchor.BN(0.001 * 1_000_000_000);

    it.skip("Initializes admin account", async () => {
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

    it.skip("Initializes player. Deposits and withdraws", async () => {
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

    it.skip("Deposits/Withdraws, when player account is delegated", async () => {
        await program.methods.delegate().rpc({ commitment: "confirmed" });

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
