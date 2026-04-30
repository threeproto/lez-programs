use nssa_core::{
    account::{AccountWithMetadata, Data},
    program::AccountPostState,
};
use poe_core::PoeProof;

pub fn revoke(
    proof_account: AccountWithMetadata,
    claimer_account: AccountWithMetadata,
    hash: [u8; 32],
) -> Vec<AccountPostState> {
    assert!(
        claimer_account.is_authorized,
        "Claimer must be authorized"
    );

    let mut proof = PoeProof::try_from(&proof_account.account.data)
        .expect("Proof account data must be a valid PoeProof");

    assert_eq!(proof.hash, hash, "Hash argument does not match stored proof");
    assert_eq!(
        proof.owner, claimer_account.account_id,
        "Only the original claimer can revoke this proof"
    );
    assert!(!proof.revoked, "Proof has already been revoked");

    proof.revoked = true;

    let mut proof_post = proof_account.account;
    proof_post.data = Data::from(&proof);

    vec![
        AccountPostState::new(proof_post),
        AccountPostState::new(claimer_account.account),
    ]
}
