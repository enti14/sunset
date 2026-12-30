//! Focused production-source tests and timings of the entity store's lookups without the renderer dependency tree.
pub use sunset_sim::store::{
    entity_store::{EntityStore, StoreView},
    key::EntityKey,
    query::{QueryControl, QueryHit, QueryRoute},
    section_index::SectionIndex,
};

#[cfg(test)]
mod test_log;
