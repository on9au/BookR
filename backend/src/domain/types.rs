//! Domain Types
//!
//! Contains core types used in the domain layer.

use std::ops::{Deref, DerefMut};

/// `UserID` type.
///
/// Strong type for user identifiers,
/// ensuring type safety and preventing accidental misuse of strings as user IDs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserId(String);

impl Deref for UserId {
    type Target = String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for UserId {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<String> for UserId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

/// `RoomID` type.
///
/// Strong type for room identifiers,
/// ensuring type safety and preventing accidental misuse of strings as room IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RoomId(i64);

impl Deref for RoomId {
    type Target = i64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for RoomId {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<i64> for RoomId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

/// `ConditionID` type.
///
/// Strong type for condition identifiers,
/// ensuring type safety and preventing accidental misuse of strings as condition IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConditionId(i64);

impl Deref for ConditionId {
    type Target = i64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ConditionId {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<i64> for ConditionId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

/// `TimeID` type.
///
/// Strong type for time identifiers,
/// ensuring type safety and preventing accidental misuse of strings as time IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimeId(i64);

impl Deref for TimeId {
    type Target = i64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for TimeId {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<i64> for TimeId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

/// `BookingID` type.
///
/// Strong type for booking identifiers,
/// ensuring type safety and preventing accidental misuse of strings as booking IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BookingId(i64);

impl Deref for BookingId {
    type Target = i64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for BookingId {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<i64> for BookingId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

/// `LockID` type.
/// Strong type for lock identifiers,
/// ensuring type safety and preventing accidental misuse of strings as lock IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LockId(i64);

impl Deref for LockId {
    type Target = i64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for LockId {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<i64> for LockId {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
