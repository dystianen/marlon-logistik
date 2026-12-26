use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Asia::Jakarta;

/// The calendar date in Asia/Jakarta at instant `now`.
pub fn today_jakarta(now: DateTime<Utc>) -> NaiveDate {
    now.with_timezone(&Jakarta).date_naive()
}
