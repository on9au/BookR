//! Pagination conversions.

use crate::{domain, presentation::dto};

impl<T, U> From<domain::OffsetPage<T>> for dto::OffsetPageDto<U>
where
    T: Into<U>,
{
    fn from(page: domain::OffsetPage<T>) -> Self {
        let items = page.items.into_iter().map(Into::into).collect();
        Self {
            items,
            offset: page.offset,
            limit: page.limit,
            total: page.total,
        }
    }
}

impl From<dto::SortDir> for domain::SortDir {
    fn from(sort_dir: dto::SortDir) -> Self {
        match sort_dir {
            dto::SortDir::Asc => Self::Asc,
            dto::SortDir::Desc => Self::Desc,
        }
    }
}
