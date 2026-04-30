use nssa_core::{
    account::{AccountWithMetadata, Data},
    program::AccountPostState,
};
use poe_core::PoeRecord;

pub fn update(target_account: AccountWithMetadata, value: u64) -> Vec<AccountPostState> {
    let record = PoeRecord { value };

    let mut target_post = target_account.account;
    target_post.data = Data::from(&record);

    vec![AccountPostState::new(target_post)]
}
