import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { X1Slots } from "../target/types/x1_slots";

export async function waitForPlayerUpdate(
    program: Program<X1Slots>,
    playerPda: anchor.web3.PublicKey,
    condition: (acc: any) => boolean,
    timeoutMs: number = 60_000
): Promise<any> {
    const start = Date.now();

    while (true) {
        try {
            const account = await program.account.player.fetch(playerPda);
            if (condition(account)) {
                return account;
            }
        } catch (err) {
            console.log("Account not ready yet...", err.message);
        }

        if (Date.now() - start > timeoutMs) {
            throw new Error(
                `Timeout waiting for VRF callback after ${timeoutMs}ms`
            );
        }

        await new Promise((resolve) => setTimeout(resolve, 1000));
    }
}
