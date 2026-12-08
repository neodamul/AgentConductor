use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Restriction {
    pub available_at: Option<i64>,
    pub observed_at: i64,
    pub reason: String,
    pub source: String,
}

/// Deliberately accepts explicit dates with seconds and a UTC offset only.
/// Localized dates and phrases such as "tomorrow at 2pm" need human scheduling.
pub fn parse_time(text: &str) -> Result<i64, String> {
    let bytes = text.as_bytes();
    if !text.is_ascii()
        || !matches!(bytes.len(), 20 | 25)
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return Err("use YYYY-MM-DDTHH:MM:SSZ or YYYY-MM-DDTHH:MM:SS+HH:MM".into());
    }
    let number = |a: usize, b: usize| -> Result<i64, String> {
        if !bytes[a..b].iter().all(u8::is_ascii_digit) {
            return Err("invalid timestamp".into());
        }
        text[a..b].parse().map_err(|_| "invalid timestamp".into())
    };
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1970..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || day < 1
        || day > days[(month - 1) as usize]
        || hour > 23
        || minute > 59
        || second > 59
    {
        return Err("invalid timestamp calendar value".into());
    }
    let offset = if bytes.len() == 20 {
        if bytes[19] != b'Z' {
            return Err("explicit timezone required".into());
        }
        0
    } else {
        if !matches!(bytes[19], b'+' | b'-') || bytes[22] != b':' {
            return Err("invalid timezone".into());
        }
        let h = number(20, 22)?;
        let m = number(23, 25)?;
        if h > 23 || m > 59 {
            return Err("invalid timezone".into());
        }
        (h * 3600 + m * 60) * if bytes[19] == b'+' { 1 } else { -1 }
    };
    let mut elapsed_days = 0;
    for y in 1970..year {
        elapsed_days += if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
            366
        } else {
            365
        };
    }
    elapsed_days += days[..(month - 1) as usize].iter().sum::<i64>() + day - 1;
    let timestamp = elapsed_days * 86400 + hour * 3600 + minute * 60 + second - offset;
    if timestamp < 0 {
        return Err("timestamp predates Unix epoch".into());
    }
    Ok(timestamp)
}

#[doc(hidden)]
pub use crate::failure_policy::{TRANSIENT_RETRY_SECONDS, UNREACHABLE_RETRY_SECONDS};

pub fn detect(payload: &serde_json::Value, message: &str, now: i64) -> Option<Restriction> {
    use crate::failure_policy::{Observation, Stage, builtin};
    let mut obs = Observation::text(Stage::Agent, message, now);
    obs.payload = payload;
    builtin(crate::protocol::Provider::Custom)
        .decide(&obs)
        .restriction
}
