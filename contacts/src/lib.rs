//! The Contacts Program implementation.
//!
//! Pure functions over `AccountWithMetadata` → `Vec<AccountPostState>`. No
//! zkVM dependency — directly unit-testable.

pub use contacts_core as core;

pub mod add_installation;
pub mod register;
pub mod revoke_installation;
