//! Time slot conversions.

use crate::{domain, infrastructure::models};

impl From<models::TimeSlot> for domain::TimeSlot {
    fn from(model: models::TimeSlot) -> Self {
        Self {
            id: model.id.into(),
            name: model.name,
            start_time: model.start_time,
            end_time: model.end_time,
            student_bookable: model.student_bookable,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

impl From<domain::TimeSlot> for models::TimeSlot {
    fn from(entity: domain::TimeSlot) -> Self {
        Self {
            id: entity.id.into(),
            name: entity.name,
            start_time: entity.start_time,
            end_time: entity.end_time,
            student_bookable: entity.student_bookable,
            created_at: entity.created_at,
            updated_at: entity.updated_at,
            deleted_at: None,
        }
    }
}

impl From<domain::CreateTimeSlot> for models::CreateTimeSlot {
    fn from(entity: domain::CreateTimeSlot) -> Self {
        Self {
            id: entity.id.map(Into::into),
            name: entity.name,
            start_time: entity.start_time,
            end_time: entity.end_time,
            student_bookable: entity.student_bookable,
        }
    }
}
