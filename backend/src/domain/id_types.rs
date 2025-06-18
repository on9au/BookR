//! Domain ID Types
//!
//! Contains core ID types used in the domain layer.

/// Defines a newtype ID type (i64 or String-based) with conversion, display, and accessor support.
///
/// Macro is used here to avoid boilerplate code for each ID type,
/// thus, conforming to the DRY principle.
///
/// Usage:
/// ```
/// # use bookr_backend::define_id_type;
/// define_id_type!(
///     /// Room ID type.
///     RoomId, i64);
///
/// define_id_type!(
///     /// User ID type.
///     UserId, String, str);
/// ```
#[macro_export]
macro_rules! define_id_type {
    // i64-backed ID
    ($(#[$meta:meta])* $name:ident, i64) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(i64);

        impl From<i64> for $name {
            fn from(value: i64) -> Self {
                Self(value)
            }
        }

        impl From<&i64> for $name {
            fn from(value: &i64) -> Self {
            Self(*value)
            }
        }

        impl From<$name> for i64 {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl From<&$name> for i64 {
            fn from(value: &$name) -> Self {
            value.0
            }
        }

        impl $name {
            /// Returns the inner integer representation of the ID.
            #[must_use]
            pub const fn value(&self) -> i64 {
                self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };

    // String-backed ID with .as_str()
    ($(#[$meta:meta])* $name:ident, String, str) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct $name(String);

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(value)
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.to_owned())
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl $name {
            /// Returns the inner string representation of the ID.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

define_id_type!(
    /// User ID type.
    UserId, String, str);

define_id_type!(
    /// Room ID type.
    RoomId, i64);

define_id_type!(
    /// Condition ID type.
    ConditionId, i64);

define_id_type!(
    /// Time ID type.
    TimeId, i64);

define_id_type!(
    /// Booking ID type.
    BookingId, i64);

define_id_type!(
    /// Lock ID type.
    LockId, i64);
