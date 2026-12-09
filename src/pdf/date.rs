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
///
/// Other date and time types, such as `chrono::DateTime` and `time::OffsetDateTime`, can be
/// converted through [std::time::SystemTime], for example `SystemTime::from(date_time)`.
///
/// A [PdfDate] is always an instant in UTC; it carries no time zone. Converting a [PdfDate] to a
/// `jiff::Timestamp` saturates: an instant outside the range a `jiff::Timestamp` can hold becomes
/// its earliest or latest value.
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
        PdfDate(SystemTime::from(timestamp))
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
}
