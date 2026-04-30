//! This crate contains core data structures and utilities for the PoE Program.

use borsh::{BorshDeserialize, BorshSerialize};
use nssa_core::account::Data;
use serde::{Deserialize, Serialize};

/// PoE Program Instruction.
#[derive(Serialize, Deserialize)]
pub enum Instruction {
    /// Store a number in the target account.
    ///
    /// Required accounts:
    /// - Target account (authorized).
    Store { value: u64 },
}

/// On-chain record holding a single number.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct PoeRecord {
    pub value: u64,
}

impl TryFrom<&Data> for PoeRecord {
    type Error = std::io::Error;

    fn try_from(data: &Data) -> Result<Self, Self::Error> {
        PoeRecord::try_from_slice(data.as_ref())
    }
}

impl From<&PoeRecord> for Data {
    fn from(record: &PoeRecord) -> Self {
        let mut data = Vec::with_capacity(std::mem::size_of_val(record));

        BorshSerialize::serialize(record, &mut data)
            .expect("Serialization to Vec should not fail");

        Data::try_from(data).expect("PoE record encoded data should fit into Data")
    }
}
