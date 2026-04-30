use nssa_core::{
    account::{Account, AccountWithMetadata, Data},
    program::{AccountPostState, Claim, PdaSeed},
};
use poe_core::PoeProof;

pub fn claim(
    proof_account: AccountWithMetadata,
    claimer_account: AccountWithMetadata,
    hash: [u8; 32],
) -> Vec<AccountPostState> {
    assert_eq!(
        proof_account.account,
        Account::default(),
        "Proof PDA must be uninitialized"
    );
    assert!(
        claimer_account.is_authorized,
        "Claimer must be authorized"
    );

    let proof = PoeProof {
        hash,
        owner: claimer_account.account_id,
        revoked: false,
    };

    let mut proof_post = proof_account.account;
    proof_post.data = Data::from(&proof);

    vec![
        AccountPostState::new_claimed(proof_post, Claim::Pda(PdaSeed::new(hash))),
        AccountPostState::new(claimer_account.account),
    ]
}
