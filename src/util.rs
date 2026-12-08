// The Forge GTV - Copyright (C) 2026 [TFG]Aciddrop
// SPDX-License-Identifier: GPL-3.0-or-later
// This program comes with ABSOLUTELY NO WARRANTY; see the LICENSE file.

//! Small shared helpers: cancellation, time formatting, shell-free process helpers.

use std::time::Duration;

use tokio::sync::watch;

/// The sending half: call `stop()` once to wake every `StopRx`.
pub struct Stop(watch::Sender<bool>);

#[derive(Clone)]
pub struct StopRx(watch::Receiver<bool>);

impl Default for Stop {
    fn default() -> Self {
        Stop::new()
    }
}

impl Stop {
    pub fn new() -> Self {
        Stop(watch::channel(false).0)
    }
    pub fn rx(&self) -> StopRx {
        StopRx(self.0.subscribe())
    }
    pub fn stop(&self) {
        let _ = self.0.send(true);
    }
}

impl Drop for Stop {
    fn drop(&mut self) {
        let _ = self.0.send(true);
    }
}

impl StopRx {
    pub fn is_stopped(&self) -> bool {
        *self.0.borrow()
    }

    /// Sleep for `d`; returns true early (and immediately next time) if stopped.
    pub async fn sleep(&mut self, d: Duration) -> bool {
        if self.is_stopped() {
            return true;
        }
        let stopped = tokio::select! {
            _ = tokio::time::sleep(d) => false,
            _ = self.0.wait_for(|v| *v) => true,
        };
        stopped || self.is_stopped()
    }

    pub async fn sleep_secs(&mut self, secs: f64) -> bool {
        self.sleep(Duration::from_secs_f64(secs.max(0.0))).await
    }
}

/// Year, month, day, hour, minute, second (UTC) of a Unix time. The day count is turned into a calendar date with
/// Howard Hinnant's `civil_from_days`, so no date library is needed for these two timestamp formats.
fn utc_parts(unix_secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let (days, rem) = (unix_secs.div_euclid(86_400), unix_secs.rem_euclid(86_400) as u32);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day, rem / 3_600, rem % 3_600 / 60, rem % 60)
}

fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn iso_at(unix_secs: i64) -> String {
    let (y, mo, d, h, mi, s) = utc_parts(unix_secs);
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z", y, mo, d, h, mi, s)
}

fn stamp_at(unix_secs: i64) -> String {
    let (y, mo, d, h, mi, s) = utc_parts(unix_secs);
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", y, mo, d, h, mi, s)
}

pub fn utc_iso() -> String {
    iso_at(unix_now())
}

pub fn utc_stamp() -> String {
    stamp_at(unix_now())
}

static SHUTTING_DOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The bot is stopping (it got its stop signal). Its child programs ending now is expected, not a crash.
pub fn shutting_down() -> bool {
    SHUTTING_DOWN.load(std::sync::atomic::Ordering::SeqCst)
}

pub fn set_shutting_down() {
    SHUTTING_DOWN.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// True when the bot was started by its service wrapper (systemd unit or Windows keep-alive loop).
/// `URT_GTV_SERVICE` is the name used before the project was renamed to The Forge GTV; it still counts.
pub fn under_service() -> bool {
    std::env::var_os("FORGE_GTV_SERVICE").is_some() || std::env::var_os("URT_GTV_SERVICE").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_timestamps_match_known_dates() {
        for (t, iso, stamp) in [
            (0, "1970-01-01T00:00:00.000Z", "19700101-000000"),
            (951_782_400, "2000-02-29T00:00:00.000Z", "20000229-000000"),
            (1_078_012_799, "2004-02-28T23:59:59.000Z", "20040228-235959"),
            (1_709_210_096, "2024-02-29T12:34:56.000Z", "20240229-123456"),
            (1_796_670_060, "2026-12-07T19:01:00.000Z", "20261207-190100"),
            (4_102_444_800, "2100-01-01T00:00:00.000Z", "21000101-000000"),
        ] {
            assert_eq!(iso_at(t), iso);
            assert_eq!(stamp_at(t), stamp);
        }
        assert_eq!(iso_at(-1), "1969-12-31T23:59:59.000Z");
        let now = utc_iso();
        assert!(now.starts_with("20") && now.ends_with(".000Z") && now.len() == 24, "{}", now);
    }

    #[tokio::test]
    async fn stop_wakes_sleepers() {
        let s = Stop::new();
        let mut a = s.rx();
        let t = tokio::spawn(async move { a.sleep(Duration::from_secs(30)).await });
        tokio::time::sleep(Duration::from_millis(50)).await;
        s.stop();
        assert!(t.await.unwrap());
        let mut b = s.rx();
        assert!(b.sleep(Duration::from_secs(30)).await); // already stopped: returns at once
    }

    #[tokio::test]
    async fn sleep_times_out_when_not_stopped() {
        let s = Stop::new();
        let mut a = s.rx();
        assert!(!a.sleep(Duration::from_millis(20)).await);
    }

    #[tokio::test]
    async fn dropping_the_sender_stops() {
        let s = Stop::new();
        let mut a = s.rx();
        drop(s);
        assert!(a.sleep(Duration::from_secs(30)).await);
    }
}
