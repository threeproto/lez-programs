use nssa_core::{
    account::{AccountWithMetadata, Data},
    program::{AccountPostState, Claim},
};
use poe_core::PoeRecord;

pub fn store(target_account: AccountWithMetadata, value: u64) -> Vec<AccountPostState> {
    assert!(
        target_account.is_authorized,
        "Target account must be authorized"
    );

    let record = PoeRecord { value };

    let mut target_post = target_account.account;
    target_post.data = Data::from(&record);

    vec![AccountPostState::new_claimed(target_post, Claim::Authorized)]
}
