//! Defines the [PdfDate] struct, a date and time value accepted by the date setters of
//! [PdfPageAnnotationCommon](crate::pdf::document::page::annotation::PdfPageAnnotationCommon).

use std::time::SystemTime;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use std::time::{Duration, UNIX_EPOCH};

/// A point in time, independent of any particular date and time crate.
///
/// Functions that accept a date take `impl Into<PdfDate>`. A [PdfDate] converts to and from:
///
/// * [std::time::SystemTime]
/// * `jiff::Timestamp`
/// * `chrono::DateTime`, when the `chrono` crate feature is enabled. This conversion exists to
///   ease migration away from `chrono` and will be removed in a future release; after that,
///   convert with `SystemTime::from(date_time)`.
///
/// Other date and time types, such as `time::OffsetDateTime`, can be converted through
/// [std::time::SystemTime].
///
/// A [PdfDate] is always an instant in UTC; it carries no time zone. Converting a [PdfDate] to a
/// `jiff::Timestamp` or a `chrono::DateTime` saturates: an instant outside the range the target
/// type can hold becomes that type's earliest or latest value.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PdfDate(pub(crate) SystemTime);

impl PdfDate {
    /// Returns the current date and time.
    #[inline]
    pub fn now() -> Self {
        // The standard system clock is not implemented on wasm32-unknown-unknown, where
        // SystemTime::now() panics; read the clock of the JavaScript host instead.
        #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
        let now = UNIX_EPOCH + Duration::from_millis(js_sys::Date::now().max(0.0) as u64);

        #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
        let now = SystemTime::now();

        now.into()
    }
}

impl From<SystemTime> for PdfDate {
    #[inline]
    fn from(time: SystemTime) -> Self {
        PdfDate(time)
    }
}

impl From<PdfDate> for SystemTime {
    #[inline]
    fn from(date: PdfDate) -> Self {
        date.0
    }
}

impl From<jiff::Timestamp> for PdfDate {
    #[inline]
    fn from(timestamp: jiff::Timestamp) -> Self {
        PdfDate(SystemTime::try_from(timestamp).unwrap_or_else(|_| PdfDate::now().0))
    }
}

/// Saturates at [jiff::Timestamp::MIN] or [jiff::Timestamp::MAX] if the [PdfDate] is outside
/// the range a `jiff::Timestamp` can hold.
impl From<PdfDate> for jiff::Timestamp {
    #[inline]
    fn from(date: PdfDate) -> Self {
        jiff::Timestamp::try_from(date.0).unwrap_or(if date.0 < std::time::UNIX_EPOCH {
            jiff::Timestamp::MIN
        } else {
            jiff::Timestamp::MAX
        })
    }
}

/// Allows a `chrono::DateTime` to be passed directly to functions accepting a date. This
/// conversion is provided by the `chrono` crate feature, which exists to ease migration away
/// from `chrono` and will be removed in a future release.
#[cfg(feature = "chrono")]
impl<Tz: chrono::TimeZone> From<chrono::DateTime<Tz>> for PdfDate {
    #[inline]
    fn from(date_time: chrono::DateTime<Tz>) -> Self {
        PdfDate(SystemTime::from(date_time))
    }
}

/// Converts a [PdfDate] to a `chrono::DateTime<Utc>`, saturating at the earliest or latest
/// value chrono can hold. This conversion is provided by the `chrono` crate feature, which
/// exists to ease migration away from `chrono` and will be removed in a future release.
#[cfg(feature = "chrono")]
impl From<PdfDate> for chrono::DateTime<chrono::Utc> {
    fn from(date: PdfDate) -> Self {
        use std::time::UNIX_EPOCH;

        let date_time = match date.0.duration_since(UNIX_EPOCH) {
            Ok(after) => i64::try_from(after.as_secs()).ok().and_then(|seconds| {
                chrono::DateTime::from_timestamp(seconds, after.subsec_nanos())
            }),
            Err(before) => {
                let before = before.duration();

                // Round down to whole seconds so the nanosecond part stays positive.
                let (seconds, nanos) = match before.subsec_nanos() {
                    0 => (before.as_secs(), 0),
                    nanos => (before.as_secs().saturating_add(1), 1_000_000_000 - nanos),
                };

                i64::try_from(seconds)
                    .ok()
                    .and_then(|seconds| chrono::DateTime::from_timestamp(-seconds, nanos))
            }
        };

        date_time.unwrap_or(if date.0 < UNIX_EPOCH {
            chrono::DateTime::<chrono::Utc>::MIN_UTC
        } else {
            chrono::DateTime::<chrono::Utc>::MAX_UTC
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    /// Compile-time check that the date setters accept the supported date types.
    #[allow(dead_code)]
    fn setters_accept_supported_date_types<
        A: crate::pdf::document::page::annotation::PdfPageAnnotationCommon,
    >(
        annotation: &mut A,
    ) {
        let _ = annotation.set_creation_date(SystemTime::now());
        let _ = annotation.set_modification_date(PdfDate::now());
        let _ = annotation.set_modification_date(jiff::Timestamp::UNIX_EPOCH);
    }

    #[test]
    fn test_system_time_round_trips() {
        let time = UNIX_EPOCH + Duration::new(914_442_720, 123_456_789);

        assert_eq!(SystemTime::from(PdfDate::from(time)), time);
    }

    #[test]
    fn test_jiff_timestamp_round_trips() {
        let timestamp = jiff::Timestamp::new(914_442_720, 123_456_789).unwrap();

        assert_eq!(
            PdfDate::from(timestamp),
            PdfDate::from(UNIX_EPOCH + Duration::new(914_442_720, 123_456_789))
        );
        assert_eq!(jiff::Timestamp::from(PdfDate::from(timestamp)), timestamp);

        let before_epoch = jiff::Timestamp::new(-1, 250_000_000).unwrap();

        assert_eq!(
            jiff::Timestamp::from(PdfDate::from(before_epoch)),
            before_epoch
        );
    }

    #[test]
    fn test_pdf_date_to_jiff_timestamp_saturates() {
        let far_future = PdfDate::from(UNIX_EPOCH + Duration::from_secs(1 << 40));

        assert_eq!(jiff::Timestamp::from(far_future), jiff::Timestamp::MAX);

        if let Some(far_past) = UNIX_EPOCH.checked_sub(Duration::from_secs(1 << 40)) {
            assert_eq!(
                jiff::Timestamp::from(PdfDate::from(far_past)),
                jiff::Timestamp::MIN
            );
        }
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn test_chrono_date_time_converts_to_pdf_date() {
        use chrono::{TimeZone, Utc};

        let date_time = Utc.with_ymd_and_hms(1998, 12, 23, 19, 52, 0).unwrap();

        assert_eq!(
            PdfDate::from(date_time),
            PdfDate::from(UNIX_EPOCH + Duration::from_secs(914_442_720))
        );
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn test_pdf_date_converts_to_chrono_date_time() {
        use chrono::{DateTime, TimeZone, Utc};

        let date_time = Utc.with_ymd_and_hms(1998, 12, 23, 19, 52, 0).unwrap()
            + chrono::Duration::nanoseconds(123_456_789);

        assert_eq!(DateTime::<Utc>::from(PdfDate::from(date_time)), date_time);

        let before_epoch = DateTime::from_timestamp(-2, 750_000_000).unwrap();

        assert_eq!(
            DateTime::<Utc>::from(PdfDate::from(before_epoch)),
            before_epoch
        );

        let far_future = PdfDate::from(UNIX_EPOCH + Duration::from_secs(1 << 50));

        assert_eq!(DateTime::<Utc>::from(far_future), DateTime::<Utc>::MAX_UTC);
    }
}
