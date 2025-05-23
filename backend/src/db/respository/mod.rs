//! Repository module for the backend.
//!
//! Houses database queries and interactions with the database.

mod bookings;
mod conditions;
mod rooms;
mod time_slots;
mod users;

pub use bookings::*;
pub use conditions::*;
pub use rooms::*;
pub use time_slots::*;
pub use users::*;

#[cfg(test)]
mod tests {
    use super::*;

    use crate::db::models;

    #[sqlx::test]
    async fn test_create_booking(pool: sqlx::PgPool) {
        let user_repository = UsersRepository::new(&pool);
        let booking_repository = BookingsRepository::new(&pool);
        let room_repository = RoomsRepository::new(&pool);
        let time_slot_repository = TimeSlotsRepository::new(&pool);
        let conditions_repository = ConditionsRepository::new(&pool);

        // Create a new dummy user
        let user = models::CreateUserBuilder::default()
            .user_id("JON0058")
            .name("John Doe")
            .password_hash("hashed_password")
            .role(models::UserRole::Student)
            .build()
            .expect("Failed to build user");

        let result = user_repository.create_user(user).await;
        result.expect("Failed to create user");

        // Create a new dummy room
        let room = models::CreateRoomBuilder::default()
            .name("PA01")
            .build()
            .expect("Failed to build room");

        let result = room_repository.create_room_with_id(1, room).await;
        result.expect("Failed to create room");

        // Create a new dummy time slot
        let time_slot = models::CreateTimeSlotBuilder::default()
            .name("Recess")
            .start_time(chrono::NaiveTime::parse_from_str("10:30", "%H:%M").unwrap())
            .end_time(chrono::NaiveTime::parse_from_str("10:54", "%H:%M").unwrap())
            .student_bookable(true)
            .build()
            .expect("Failed to build time slot");

        let result = time_slot_repository
            .create_time_slot_with_id(1, time_slot)
            .await;
        result.expect("Failed to create time slot");

        // Create a new dummy condition
        let condition = models::CreateConditionBuilder::default()
            .description("Condition 1 description")
            .build()
            .expect("Failed to build condition");

        let result = conditions_repository
            .create_condition_with_id(1, condition)
            .await;
        result.expect("Failed to create condition");

        // Create a new booking
        let booking = models::CreateBookingBuilder::default()
            .user_id("JON0058")
            .room_id(1)
            .date(chrono::NaiveDate::parse_from_str("2025-01-01", "%Y-%m-%d").unwrap())
            .time_id(1)
            .status(models::BookingStatus::Pending)
            .build()
            .expect("Failed to build booking");

        let result = booking_repository.create_booking_with_id(1, booking).await;
        result.expect("Failed to create booking");
    }
}
