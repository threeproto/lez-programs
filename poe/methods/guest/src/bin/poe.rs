#![no_main]

use spel_framework::prelude::*;
use nssa_core::account::AccountWithMetadata;

risc0_zkvm::guest::entry!(main);

#[lez_program(instruction = "poe_core::Instruction")]
mod poe {
    #[allow(unused_imports)]
    use super::*;

    /// Store a number in the target account.
    /// The target account must be uninitialized and authorized; this
    /// instruction takes ownership of it on behalf of the poe program.
    #[instruction]
    pub fn store(
        #[account(init, signer)] target_account: AccountWithMetadata,
        value: u64,
    ) -> SpelResult {
        Ok(SpelOutput::states_only(poe_program::store::store(
            target_account,
            value,
        )))
    }

    /// Update the number stored in an existing target account.
    /// The target account must already be owned by the poe program
    /// and authorized by the caller for this transaction.
    #[instruction]
    pub fn update(
        #[account(mut, signer)] target_account: AccountWithMetadata,
        value: u64,
    ) -> SpelResult {
        Ok(SpelOutput::states_only(poe_program::update::update(
            target_account,
            value,
        )))
    }
}
