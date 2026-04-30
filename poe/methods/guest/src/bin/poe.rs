#![no_main]

use spel_framework::prelude::*;
use nssa_core::account::{AccountId, AccountWithMetadata};

risc0_zkvm::guest::entry!(main);

// IDL-only mirror of `poe_core::PoeProof`. The `#[account_type]` marker is
// scanned by `idl-gen` from this file's top level (it does not recurse into
// the `#[lez_program]` module). Must stay byte-for-byte equivalent in Borsh
// layout to `poe_core::PoeProof`, which is what runtime code actually uses.
#[derive(BorshSerialize, BorshDeserialize)]
#[account_type]
pub struct PoeProof {
    pub hash: [u8; 32],
    pub owner: AccountId,
    pub revoked: bool,
}

#[lez_program(instruction = "poe_core::Instruction")]
mod poe {
    #[allow(unused_imports)]
    use super::*;

    /// Claim a proof of existence for the given file hash.
    /// The proof is stored in a PDA seeded by the hash, owned by the poe program.
    #[instruction]
    pub fn claim(
        #[account(init, pda = arg("hash"))] proof_account: AccountWithMetadata,
        #[account(signer)] claimer_account: AccountWithMetadata,
        hash: [u8; 32],
    ) -> SpelResult {
        Ok(SpelOutput::states_only(poe_program::claim::claim(
            proof_account,
            claimer_account,
            hash,
        )))
    }

    /// Revoke a previously-claimed proof. Only the original claimer can revoke.
    #[instruction]
    pub fn revoke(
        #[account(mut, pda = arg("hash"))] proof_account: AccountWithMetadata,
        #[account(signer)] claimer_account: AccountWithMetadata,
        hash: [u8; 32],
    ) -> SpelResult {
        Ok(SpelOutput::states_only(poe_program::revoke::revoke(
            proof_account,
            claimer_account,
            hash,
        )))
    }
}
