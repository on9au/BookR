//! Booking service module.
use std::sync::Arc;

use crate::infrastructure::repository::BookingRepository;

/// Booking service struct.
#[derive(Debug)]
pub struct BookingService {
    booking_repo: Arc<BookingRepository>,
}

impl BookingService {
    /// Creates a new instance of `BookingService`.
    ///
    /// # Arguments
    /// - `booking_repo`: An instance of `BookingRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `BookingService`.
    pub fn new(booking_repo: impl Into<Arc<BookingRepository>>) -> Self {
        Self {
            booking_repo: booking_repo.into(),
        }
    }
}
