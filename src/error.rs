//! Error type shared by every module.

use std::fmt;

/// A QNX `errno` value returned by a failed kernel or library call.
///
/// The kernel calls are invoked through their `_r` variants, which return
/// the error as a value instead of writing thread-local `errno`, so an
/// `Errno` is always the exact code the kernel produced.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Errno(i32);

/// Shorthand for `Result<T, Errno>`.
pub type Result<T> = std::result::Result<T, Errno>;

impl Errno {
    /// Wraps a raw, positive `errno` value.
    pub const fn new(raw: i32) -> Self {
        Errno(raw)
    }

    /// Converts the return value of a QNX `_r` call (`-errno` on failure) into
    /// a `Result`. Non-negative values are returned unchanged.
    pub fn from_ret(ret: i64) -> Result<i64> {
        if ret < 0 {
            Err(Errno(i32::try_from(ret.unsigned_abs()).unwrap_or(i32::MAX)))
        } else {
            Ok(ret)
        }
    }

    /// The raw `errno` value.
    pub const fn raw(self) -> i32 {
        self.0
    }
}

impl From<Errno> for std::io::Error {
    fn from(e: Errno) -> Self {
        // Uses the *target's* strerror table, so this is only meaningful
        // when running on QNX (errno numbering differs between OSes).
        std::io::Error::from_raw_os_error(e.0)
    }
}

impl fmt::Debug for Errno {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Errno({})", self.0)
    }
}

impl fmt::Display for Errno {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if cfg!(target_os = "qnx") {
            write!(f, "{} (errno {})", std::io::Error::from(*self), self.0)
        } else {
            write!(f, "errno {}", self.0)
        }
    }
}

impl std::error::Error for Errno {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_ret_maps_negative_to_errno() {
        assert_eq!(Errno::from_ret(-22), Err(Errno::new(22)));
        assert_eq!(Errno::from_ret(0), Ok(0));
        assert_eq!(Errno::from_ret(7), Ok(7));
    }

    #[test]
    fn from_ret_does_not_overflow_on_extreme_values() {
        assert_eq!(Errno::from_ret(i64::MIN), Err(Errno::new(i32::MAX)));
    }
}
