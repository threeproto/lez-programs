#![no_main]

use spel_framework::prelude::*;
use nssa_core::account::AccountWithMetadata;

risc0_zkvm::guest::entry!(main);

#[lez_program(instruction = "poe_core::Instruction")]
mod poe {
    #[allow(unused_imports)]
    use super::*;

    /// Store a number in the target account.
    /// The target account must be authorized.
    #[instruction]
    pub fn store(target_account: AccountWithMetadata, value: u64) -> SpelResult {
        Ok(SpelOutput::states_only(poe_program::store::store(
            target_account,
            value,
        )))
    }
}
