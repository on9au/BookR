//! Booking service module.
use std::sync::Arc;

use crate::infrastructure::repository::BookingRepository;

/// Booking service struct.
#[derive(Debug)]
pub struct BookingService {
    booking_repo: Arc<BookingRepository>,
}
