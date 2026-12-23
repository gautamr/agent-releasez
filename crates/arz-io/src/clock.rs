//! The clock, read only by `arz tag` for the time of a confirmation. Facts never depend on it.

use arz_core::{Code, Problem};

/// Seconds since the Unix epoch, now.
///
/// # Errors
///
/// The system clock is before 1970 or past what fits.
pub fn now_seconds() -> Result<i64, Problem> {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_secs()).ok())
        .ok_or_else(|| {
            Problem::error(
                Code::Internal,
                "the system clock is before 1970; set it before tagging a deploy",
            )
        })
}
