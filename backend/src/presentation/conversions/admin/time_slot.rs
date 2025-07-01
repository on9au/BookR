//! Admin Time Slot conversions.

use crate::{domain, presentation::dto};

impl From<domain::TimeSlot> for dto::TimeSlotAdmin {
    fn from(ts: domain::TimeSlot) -> Self {
        Self {
            id: ts.id.into(),
            name: ts.name,
            start_time: ts.start_time,
            end_time: ts.end_time,
            student_bookable: ts.student_bookable,
            created_at: ts.created_at,
            updated_at: ts.updated_at,
        }
    }
}
