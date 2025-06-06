//! Test utilities for the booking repository.
//!
//! Contains functions and constants used for testing the booking repository.
//!
//! This module should not be used in production code.

#![allow(dead_code)] // Allow dead code for test utilities

use std::sync::Arc;

use crate::infrastructure::models::{self, BookingDetails};

/// Helper function to insert a test user into the database.
///
/// # Arguments
/// - `pool` - A reference to the database connection pool.
///
/// # Returns
/// A string representing the user ID of the inserted test user.
///
/// # Panics
/// Panics if the database operation fails.
pub async fn insert_test_user(pool: Arc<sqlx::PgPool>) -> String {
    let repo = crate::infrastructure::repository::UserRepository::new(pool);

    let user_id = uuid::Uuid::new_v4().to_string();

    let user = models::CreateUserBuilder::default()
        .user_id(user_id.clone())
        .name("Test User".to_string())
        .password_hash("hashed_password".to_string())
        .role(models::UserRole::Student)
        .build()
        .unwrap();

    repo.create_user(user).await.unwrap();

    user_id
}

/// Helper function to insert a test room into the database.
///
/// # Arguments
/// - `pool` - A reference to the database connection pool.
///
/// # Returns
/// An integer representing the room ID of the inserted test room.
///
/// # Panics
/// Panics if the database operation fails.
pub async fn insert_test_room(pool: Arc<sqlx::PgPool>) -> i64 {
    let repo = crate::infrastructure::repository::RoomRepository::new(pool);

    let room = models::CreateRoomBuilder::default()
        .name("Test Room".to_string())
        .build()
        .unwrap();

    repo.create_room(room).await.unwrap()
}

/// Helper function to insert a test time slot into the database.
///
/// # Arguments
/// - `pool` - A reference to the database connection pool.
///
/// # Returns
/// An integer representing the time slot ID of the inserted test time slot.
///
/// # Panics
/// Panics if the database operation fails.
pub async fn insert_test_time_slot(pool: Arc<sqlx::PgPool>) -> i64 {
    let repo = crate::infrastructure::repository::TimeSlotRepository::new(pool);

    let time_slot = models::CreateTimeSlotBuilder::default()
        .name("Test Time Slot".to_string())
        .start_time(chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap())
        .end_time(chrono::NaiveTime::from_hms_opt(10, 0, 0).unwrap())
        .student_bookable(true)
        .build()
        .unwrap();

    repo.create_time_slot(time_slot).await.unwrap()
}

/// Helper function to insert a test booking into the database.
///
/// Calls the necessary helper functions to create a user, room, and time slot
///
/// # Arguments
/// - `pool` - A reference to the database connection pool.
///
/// # Returns
/// An integer representing the booking ID of the inserted test booking.
///
/// # Panics
/// Panics if the database operation fails.
pub async fn insert_test_booking(pool: Arc<sqlx::PgPool>) -> i64 {
    let repo = crate::infrastructure::repository::BookingRepository::new(pool.clone());

    let booking = models::CreateBookingBuilder::default()
        .user_id(insert_test_user(pool.clone()).await)
        .room_id(insert_test_room(pool.clone()).await)
        .date(chrono::NaiveDate::from_ymd_opt(2023, 10, 1).unwrap())
        .time_id(insert_test_time_slot(pool).await)
        .status(models::BookingStatus::Pending)
        .details(BookingDetails::Student {
            purpose: "Test booking".to_string(),
            attendees: "Test attendee".to_string(),
            requirements: "Test requirements".to_string(),
        })
        .build()
        .unwrap();

    repo.create_booking(booking).await.unwrap()
}

/// Helper function to insert a test condition into the database.
///
/// # Arguments
/// - `pool` - A reference to the database connection pool.
///
/// # Returns
/// An integer representing the condition ID of the inserted test condition.
///
/// # Panics
/// Panics if the database operation fails.
pub async fn insert_test_condition(pool: Arc<sqlx::PgPool>) -> i64 {
    let repo = crate::infrastructure::repository::ConditionRepository::new(pool);

    let condition = models::CreateConditionBuilder::default()
        .description("Test Description".to_string())
        .build()
        .unwrap();

    repo.create_condition(condition).await.unwrap()
}
