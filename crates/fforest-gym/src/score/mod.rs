//! Pure, supplied score comparisons. A numerical result is not a promotion,
//! sealed-world receipt, proof review or allocation of a statistical budget.

mod bounded;
pub mod continuation;
mod discounted;
pub mod episode;
mod experiments;
pub use experiments::*;
mod outcomes;
pub mod promotion;
mod record;
mod slate;
pub mod terminal;

pub use bounded::*;
pub use discounted::discounted_enclosure;
pub use outcomes::*;
pub use slate::*;
