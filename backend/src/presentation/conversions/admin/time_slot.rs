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

impl From<dto::CreateTimeSlotAdmin> for domain::CreateTimeSlot {
    fn from(create_time_slot: dto::CreateTimeSlotAdmin) -> Self {
        Self {
            id: None,
            name: create_time_slot.name,
            start_time: create_time_slot.start_time,
            end_time: create_time_slot.end_time,
            student_bookable: create_time_slot.student_bookable,
        }
    }
}
