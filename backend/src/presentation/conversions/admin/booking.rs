//! Admin Booking conversions.

use crate::{domain, presentation::dto};

impl
    From<(
        domain::Booking,
        Option<&domain::Room>,
        Option<&domain::TimeSlot>,
    )> for dto::BookingAdmin
{
    fn from(
        (booking, room, time): (
            domain::Booking,
            Option<&domain::Room>,
            Option<&domain::TimeSlot>,
        ),
    ) -> Self {
        Self {
            id: booking.id.into(),
            user_id: booking.user_id.to_string(),
            room_name: room.map(|x| x.name.to_string()),
            date: booking.date.into(),
            time_slot_name: time.map(|x| x.name.to_string()),
            status: booking.status.into(),
            created_at: booking.created_at,
            updated_at: booking.updated_at,
        }
    }
}

impl
    From<(
        domain::Booking,
        domain::User,
        Option<domain::Room>,
        Option<domain::TimeSlot>,
    )> for dto::BookingDetailedAdmin
{
    fn from(
        (booking, user, room, time): (
            domain::Booking,
            domain::User,
            Option<domain::Room>,
            Option<domain::TimeSlot>,
        ),
    ) -> Self {
        Self {
            id: booking.id.into(),
            user: user.into(),
            room: room.map(Into::into),
            date: booking.date.into(),
            time: time.map(Into::into),
            status: booking.status.into(),
            details: booking.details.into(),
            created_at: booking.created_at,
            updated_at: booking.updated_at,
        }
    }
}

impl From<dto::BookingBlockoutAdminCreator> for domain::BlockoutSeriesCommand {
    fn from(creator: dto::BookingBlockoutAdminCreator) -> Self {
        Self {
            room_id: creator.room_id.into(),
            time_id: creator.time_id.into(),
            recurrence: creator.recurrence.into(),
            date: creator.date.into(),
            reason: creator.reason.into(),
        }
    }
}

impl From<dto::BlockoutRecurrence> for domain::BlockoutRecurrence {
    fn from(recurrence: dto::BlockoutRecurrence) -> Self {
        match recurrence {
            dto::BlockoutRecurrence::None => Self::None,
            dto::BlockoutRecurrence::Daily { end_date, interval } => Self::Daily {
                end_date: end_date.into(),
                interval,
            },
            dto::BlockoutRecurrence::Weekly {
                end_date,
                interval,
                weekdays,
            } => Self::Weekly {
                end_date: end_date.into(),
                interval,
                weekdays: weekdays.into_iter().map(Into::into).collect(),
            },
        }
    }
}

impl From<chrono::Weekday> for dto::WeekdayDto {
    fn from(day: chrono::Weekday) -> Self {
        match day {
            chrono::Weekday::Mon => Self::Mon,
            chrono::Weekday::Tue => Self::Tue,
            chrono::Weekday::Wed => Self::Wed,
            chrono::Weekday::Thu => Self::Thu,
            chrono::Weekday::Fri => Self::Fri,
            chrono::Weekday::Sat => Self::Sat,
            chrono::Weekday::Sun => Self::Sun,
        }
    }
}

impl From<dto::WeekdayDto> for chrono::Weekday {
    fn from(day: dto::WeekdayDto) -> Self {
        match day {
            dto::WeekdayDto::Mon => Self::Mon,
            dto::WeekdayDto::Tue => Self::Tue,
            dto::WeekdayDto::Wed => Self::Wed,
            dto::WeekdayDto::Thu => Self::Thu,
            dto::WeekdayDto::Fri => Self::Fri,
            dto::WeekdayDto::Sat => Self::Sat,
            dto::WeekdayDto::Sun => Self::Sun,
        }
    }
}
