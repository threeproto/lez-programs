//! Core data structures for the Contacts Program.
//!
//! Each chain account may register **one** Contact record, stored in a PDA
//! seeded by that account's `account_id`. The record binds the chain account
//! to a single off-chain signing public key (verifying key) and lists the
//! installation public keys authorized to act under it.

use borsh::{BorshDeserialize, BorshSerialize};
use nssa_core::account::Data;
use serde::{Deserialize, Serialize};

/// Contacts Program Instruction.
#[derive(Serialize, Deserialize)]
pub enum Instruction {
    /// Register a new Contact for the calling chain account.
    ///
    /// Required accounts:
    /// - Contact account (PDA seeded by the caller's account_id, uninitialized).
    /// - User account (authorized; the caller).
    Register { signing_pubkey: [u8; 32] },

    /// Add an installation public key to the caller's Contact.
    ///
    /// Required accounts:
    /// - Contact account (PDA seeded by the caller's account_id, initialized).
    /// - User account (authorized; the caller).
    AddInstallation { installation: [u8; 32] },

    /// Revoke an installation public key from the caller's Contact.
    ///
    /// Required accounts:
    /// - Contact account (PDA seeded by the caller's account_id, initialized).
    /// - User account (authorized; the caller).
    RevokeInstallation { installation: [u8; 32] },
}

/// On-chain record binding a chain account to a signing key and a set of
/// installation keys.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct ContactRecord {
    /// The off-chain signing key (Ed25519 verifying key) this account claims.
    pub signing_pubkey: [u8; 32],
    /// Installation public keys (Ed25519) authorized under `signing_pubkey`.
    pub installations: Vec<[u8; 32]>,
}

impl TryFrom<&Data> for ContactRecord {
    type Error = std::io::Error;

    fn try_from(data: &Data) -> Result<Self, Self::Error> {
        ContactRecord::try_from_slice(data.as_ref())
    }
}

impl From<&ContactRecord> for Data {
    fn from(record: &ContactRecord) -> Self {
        let mut buf = Vec::with_capacity(32 + 4 + record.installations.len() * 32);

        BorshSerialize::serialize(record, &mut buf)
            .expect("Serialization to Vec should not fail");

        Data::try_from(buf).expect("Contact record encoded data should fit into Data")
    }
}
