use nssa_core::{
    account::{AccountWithMetadata, Data},
    program::AccountPostState,
};
use contacts_core::ContactRecord;

pub fn add_installation(
    contact_account: AccountWithMetadata,
    user_account: AccountWithMetadata,
    installation: [u8; 32],
) -> Vec<AccountPostState> {
    assert!(user_account.is_authorized, "User must be authorized");

    let mut record = ContactRecord::try_from(&contact_account.account.data)
        .expect("Contact account data must be a valid ContactRecord");

    assert!(
        !record.installations.contains(&installation),
        "Installation is already registered"
    );

    record.installations.push(installation);

    let mut contact_post = contact_account.account;
    contact_post.data = Data::from(&record);

    vec![
        AccountPostState::new(contact_post),
        AccountPostState::new(user_account.account),
    ]
}
