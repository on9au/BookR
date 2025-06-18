//! Time Slot conversions.

use crate::{domain, presentation::dto};

impl From<domain::TimeSlot> for dto::TimeSlotStudent {
    fn from(ts: domain::TimeSlot) -> Self {
        Self {
            id: ts.id.into(),
            name: ts.name,
            start_time: ts.start_time,
            end_time: ts.end_time,
            student_bookable: ts.student_bookable,
        }
    }
}
