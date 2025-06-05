//! Availability module for the backend.
//!
//! Houses database queries and interactions related to booking availabilities.

use crate::db::models;

/// Availability repository struct.
///
/// This struct is responsible for interacting with availability data in the database.
#[derive(Debug)]
pub struct AvailabilityRepository<'a> {
    db: &'a sqlx::PgPool,
}

impl<'a> AvailabilityRepository<'a> {
    /// Creates a new instance of `AvailabilityRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// A new instance of `AvailabilityRepository`.
    #[must_use]
    pub const fn new(db: &'a sqlx::PgPool) -> Self {
        Self { db }
    }

    /// Internal helper method to create a bookings repository.
    ///
    /// # Returns
    /// A new instance of `AvailabilityRepository`.
    #[must_use]
    const fn bookings(&self) -> AvailabilityRepository<'_> {
        AvailabilityRepository::new(self.db)
    }

    /// Internal helper method to create a temporary locks repository.
    ///
    /// # Returns
    /// A new instance of `AvailabilityRepository`.
    #[must_use]
    const fn temporary_locks(&self) -> AvailabilityRepository<'_> {
        AvailabilityRepository::new(self.db)
    }

    /// Returns available time slots given a specific date.
    ///
    /// # Arguments
    /// - `date` - The date for which to retrieve available time slots.
    ///
    /// # Returns
    /// A vector of available time slots for the specified date.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_available_time_slots(
        &self,
        date: chrono::NaiveDate,
    ) -> anyhow::Result<Vec<models::TimeSlot>> {
        todo!()
    }
}
