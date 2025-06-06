//! Booking service for managing bookings in the system.

use crate::db::repository::BookingsRepository;

/// Booking service struct.
#[derive(Debug)]
pub struct BookingService {
    booking_repo: BookingsRepository,
}
