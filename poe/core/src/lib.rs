//! Core data structures for the PoE (Proof of Existence) Program.

use borsh::{BorshDeserialize, BorshSerialize};
use nssa_core::account::{AccountId, Data};
use serde::{Deserialize, Serialize};

/// PoE Program Instruction.
#[derive(Serialize, Deserialize)]
pub enum Instruction {
    /// Claim a proof of existence for a given file hash.
    ///
    /// Required accounts:
    /// - Proof account (PDA seeded by `hash`, uninitialized).
    /// - Claimer account (authorized).
    Claim { hash: [u8; 32] },

    /// Revoke a previously-claimed proof. Only the original claimer can revoke.
    ///
    /// Required accounts:
    /// - Proof account (PDA seeded by `hash`, initialized, owned by this program).
    /// - Claimer account (authorized; must match the recorded owner).
    Revoke { hash: [u8; 32] },
}

/// On-chain record for a claimed proof of existence.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct PoeProof {
    /// The file hash this proof attests to.
    pub hash: [u8; 32],
    /// The account that claimed this proof.
    pub owner: AccountId,
    /// True once the owner has revoked the claim.
    pub revoked: bool,
}

impl TryFrom<&Data> for PoeProof {
    type Error = std::io::Error;

    fn try_from(data: &Data) -> Result<Self, Self::Error> {
        PoeProof::try_from_slice(data.as_ref())
    }
}

impl From<&PoeProof> for Data {
    fn from(proof: &PoeProof) -> Self {
        let mut data = Vec::with_capacity(std::mem::size_of_val(proof));

        BorshSerialize::serialize(proof, &mut data)
            .expect("Serialization to Vec should not fail");

        Data::try_from(data).expect("PoE proof encoded data should fit into Data")
    }
}
