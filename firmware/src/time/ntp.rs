//! SNTP time sync and zero-dependency RFC3339 UTC timestamp formatting.

use std::time::{SystemTime, UNIX_EPOCH};

/// Minimum believable Unix epoch (2025-01-01T00:00:00Z) to reject unsynced 1970 clocks.
pub const MIN_VALID_UNIX_SECS: u64 = 1_735_689_600;

/// Returns RFC3339 UTC timestamp (e.g. `2026-12-21T12:30:00Z`), or `None` if clock isn't synced.
pub fn current_utc_rfc3339() -> Option<String> {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    format_unix_rfc3339(secs)
}

pub fn format_unix_rfc3339(unix_secs: u64) -> Option<String> {
    if unix_secs < MIN_VALID_UNIX_SECS {
        return None;
    }
    let days = (unix_secs / 86_400) as i64;
    let secs_of_day = unix_secs % 86_400;
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;
    let second = secs_of_day % 60;
    let (year, month, day) = civil_from_days(days);
    Some(format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"
    ))
}

/// Howard Hinnant's civil-from-days algorithm (Gregorian UTC calendar).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m as u32, d as u32)
}

#[cfg(target_os = "espidf")]
pub struct NtpSync {
    _sntp: esp_idf_svc::sntp::EspSntp<'static>,
}

#[cfg(target_os = "espidf")]
impl NtpSync {
    pub fn start() -> anyhow::Result<Self> {
        let sntp = esp_idf_svc::sntp::EspSntp::new_default()?;
        Ok(Self { _sntp: sntp })
    }

    pub fn is_synced(&self) -> bool {
        current_utc_rfc3339().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsynced_epoch_and_formats_known_utc() {
        assert_eq!(format_unix_rfc3339(1_000), None);
        // 2026-12-21T10:30:00Z
        assert_eq!(
            format_unix_rfc3339(1_797_849_000),
            Some("2026-12-21T10:30:00Z".to_string())
        );
    }
}
