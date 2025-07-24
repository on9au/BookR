//! Utility functions.

use std::collections::HashSet;

use crate::presentation::dto::PaginationParams;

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

/// Utility function to clamp pagination parameters.
///
/// # Arguments
/// - `pagination` - Pagination parameters
///
/// # Returns
/// (`limit`, `offset`) where
/// - `limit` is the clamped number of items per page,
/// - `offset` is the calculated offset for database queries.
pub(crate) fn clamp_pagination(pagination: &PaginationParams) -> (u64, u64) {
    let page = pagination.page.unwrap_or(1).max(1);
    let limit = pagination.per_page.unwrap_or(10).clamp(1, 100);
    let offset = (page - 1) * limit;
    (limit, offset)
}
