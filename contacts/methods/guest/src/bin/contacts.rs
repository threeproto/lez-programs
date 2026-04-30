#![no_main]

use spel_framework::prelude::*;
use nssa_core::account::AccountWithMetadata;

risc0_zkvm::guest::entry!(main);

// IDL-only mirror of `contacts_core::ContactRecord`. The `#[account_type]`
// marker is scanned by `idl-gen` from this file's top level (it does not
// recurse into the `#[lez_program]` module). Must stay byte-for-byte
// equivalent in Borsh layout to `contacts_core::ContactRecord`, which is
// what runtime code actually uses.
#[derive(BorshSerialize, BorshDeserialize)]
#[account_type]
pub struct ContactRecord {
    pub signing_pubkey: [u8; 32],
    pub installations: Vec<[u8; 32]>,
}

#[lez_program(instruction = "contacts_core::Instruction")]
mod contacts {
    #[allow(unused_imports)]
    use super::*;

    /// Register a new Contact for the calling chain account.
    /// PDA is seeded by `user.account_id`, so each chain account has at most
    /// one Contact, addressable deterministically by anyone who knows the id.
    #[instruction]
    pub fn register(
        #[account(init, pda = account("user.id"))]
        contact_account: AccountWithMetadata,
        #[account(signer)]
        user_account: AccountWithMetadata,
        signing_pubkey: [u8; 32],
    ) -> SpelResult {
        Ok(SpelOutput::states_only(
            contacts_program::register::register(
                contact_account,
                user_account,
                signing_pubkey,
            ),
        ))
    }

    /// Add an installation public key to the caller's Contact.
    /// Authorization is enforced by the PDA-seed match: the framework
    /// rejects the call unless `contact_account.id == derive(program_id, user.id)`.
    #[instruction]
    pub fn add_installation(
        #[account(mut, pda = account("user.id"))]
        contact_account: AccountWithMetadata,
        #[account(signer)]
        user_account: AccountWithMetadata,
        installation: [u8; 32],
    ) -> SpelResult {
        Ok(SpelOutput::states_only(
            contacts_program::add_installation::add_installation(
                contact_account,
                user_account,
                installation,
            ),
        ))
    }

    /// Revoke an installation public key from the caller's Contact.
    #[instruction]
    pub fn revoke_installation(
        #[account(mut, pda = account("user.id"))]
        contact_account: AccountWithMetadata,
        #[account(signer)]
        user_account: AccountWithMetadata,
        installation: [u8; 32],
    ) -> SpelResult {
        Ok(SpelOutput::states_only(
            contacts_program::revoke_installation::revoke_installation(
                contact_account,
                user_account,
                installation,
            ),
        ))
    }
}
