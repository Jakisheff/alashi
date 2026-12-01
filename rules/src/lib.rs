//! alashi-rules: единственный источник истины правил игры.
//! Ончейн-программа и off-chain симулятор зависят от этого крейта;
//! расхождение правил между ними невозможно по построению
//! (ARCH_TRAINING_CAMP.md, слой L1).

pub mod actions;
#[cfg(feature = "cadag")]
pub mod cadag;
pub mod constants;
pub mod error;
pub mod laws;
pub mod legal;
pub mod logic;
pub mod sim;
pub mod state;
pub mod transitions;

#[cfg(feature = "cadag")]
pub use cadag::{
    branch, canonical_state_hash, merge, Branch, MergeConflict, MergeResult, StateHash,
};
pub use laws::*;
pub use legal::*;
pub use logic::*;
pub use state::*;

/// Реэкспорт для downstream-крейтов (arena, indexer): Pubkey без
/// прямой зависимости от anchor-lang.
pub use anchor_lang;
