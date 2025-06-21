//! Utility functions.

use std::collections::HashSet;

/// Utility function to collect unique IDs from a slice of items.
///
/// # Arguments
/// - `items` - A slice of items from which to collect IDs.
/// - `get_id` - A closure that extracts the ID from each item.
///
/// # Returns
/// A vec of unique IDs.
pub(crate) fn collect_unique_ids<T, Id, F>(items: &[T], get_id: F) -> Vec<Id>
where
    Id: Eq + std::hash::Hash + Clone,
    F: Fn(&T) -> Id,
{
    let mut seen = HashSet::new();
    items
        .iter()
        .map(get_id)
        .filter(|id| seen.insert(id.clone()))
        .collect()
}
