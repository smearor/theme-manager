//! The schema roots: [`QueryRoot`] reads the snapshot, [`MutationRoot`]
//! dispatches confirmed commands, [`SubscriptionRoot`] streams events
//! and state changes.

mod mutation;
mod query;
mod subscription;

pub use mutation::MutationRoot;
pub use query::QueryRoot;
pub use subscription::SubscriptionRoot;
