//! Domain Types
//!
//! Contains core types used in the domain layer.

/// `UserID` type.
///
/// Strong type for user identifiers,
/// ensuring type safety and preventing accidental misuse of strings as user IDs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserId(String);

impl From<String> for UserId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for UserId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl From<UserId> for String {
    fn from(user_id: UserId) -> Self {
        user_id.0
    }
}

impl UserId {
    /// Returns the inner string representation of the user ID.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// `RoomID` type.
///
/// Strong type for room identifiers,
/// ensuring type safety and preventing accidental misuse of strings as room IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RoomId(i64);

impl From<i64> for RoomId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<RoomId> for i64 {
    fn from(room_id: RoomId) -> Self {
        room_id.0
    }
}

impl RoomId {
    /// Returns the inner integer representation of the room ID.
    #[must_use]
    pub const fn value(&self) -> i64 {
        self.0
    }
}

/// `ConditionID` type.
///
/// Strong type for condition identifiers,
/// ensuring type safety and preventing accidental misuse of strings as condition IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConditionId(i64);

impl From<i64> for ConditionId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<ConditionId> for i64 {
    fn from(condition_id: ConditionId) -> Self {
        condition_id.0
    }
}

impl ConditionId {
    /// Returns the inner integer representation of the condition ID.
    #[must_use]
    pub const fn value(&self) -> i64 {
        self.0
    }
}

/// `TimeID` type.
///
/// Strong type for time identifiers,
/// ensuring type safety and preventing accidental misuse of strings as time IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimeId(i64);

impl From<i64> for TimeId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<TimeId> for i64 {
    fn from(time_id: TimeId) -> Self {
        time_id.0
    }
}

impl TimeId {
    /// Returns the inner integer representation of the time ID.
    #[must_use]
    pub const fn value(&self) -> i64 {
        self.0
    }
}

/// `BookingID` type.
///
/// Strong type for booking identifiers,
/// ensuring type safety and preventing accidental misuse of strings as booking IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BookingId(i64);

impl From<i64> for BookingId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<BookingId> for i64 {
    fn from(booking_id: BookingId) -> Self {
        booking_id.0
    }
}

impl BookingId {
    /// Returns the inner integer representation of the booking ID.
    #[must_use]
    pub const fn value(&self) -> i64 {
        self.0
    }
}

/// `LockID` type.
/// Strong type for lock identifiers,
/// ensuring type safety and preventing accidental misuse of strings as lock IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LockId(i64);

impl From<i64> for LockId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<LockId> for i64 {
    fn from(lock_id: LockId) -> Self {
        lock_id.0
    }
}

impl LockId {
    /// Returns the inner integer representation of the lock ID.
    #[must_use]
    pub const fn value(&self) -> i64 {
        self.0
    }
}
