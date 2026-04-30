use nssa_core::{
    account::{Account, AccountWithMetadata, Data},
    program::{AccountPostState, Claim, PdaSeed},
};
use contacts_core::ContactRecord;

pub fn register(
    contact_account: AccountWithMetadata,
    user_account: AccountWithMetadata,
    signing_pubkey: [u8; 32],
) -> Vec<AccountPostState> {
    assert_eq!(
        contact_account.account,
        Account::default(),
        "Contact PDA must be uninitialized"
    );
    assert!(user_account.is_authorized, "User must be authorized");

    let record = ContactRecord {
        signing_pubkey,
        installations: Vec::new(),
    };

    let mut contact_post = contact_account.account;
    contact_post.data = Data::from(&record);

    let user_account_id_bytes = user_account.account_id.to_bytes();

    vec![
        AccountPostState::new_claimed(
            contact_post,
            Claim::Pda(PdaSeed::new(user_account_id_bytes)),
        ),
        AccountPostState::new(user_account.account),
    ]
}
