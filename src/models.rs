use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};

#[derive(Clone, Debug)]
pub struct Game {
    pub id: i64,
    pub name: String,
    pub exe_path: String,
    pub cover_image_path: Option<String>,
    pub date_added: String,
    pub total_playtime_seconds: i64,
    pub last_played: Option<String>,
    pub emblem: i64,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub id: i64,
    pub game_id: i64,
    pub start_time: String,
    pub end_time: Option<String>,
    pub duration_seconds: Option<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct TopGame {
    pub id: i64,
    pub name: String,
    pub seconds: i64,
    pub percentage: f64,
}

#[derive(Clone, Debug)]
pub struct LastPlayed {
    pub time: String,
    pub game_name: String,
}

#[derive(Clone, Debug, Default)]
pub struct CombinedStats {
    pub total_games: i64,
    pub total_playtime_seconds: i64,
    pub total_sessions: i64,
    pub avg_session_seconds: i64,
    pub top_game: Option<TopGame>,
    pub last_played: Option<LastPlayed>,
}

pub fn parse_dt(s: &str) -> Option<NaiveDateTime> {
    for fmt in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
    ] {
        if let Ok(d) = NaiveDateTime::parse_from_str(s, fmt) {
            return Some(d);
        }
    }
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .ok()
        .and_then(|d| d.and_hms_opt(0, 0, 0))
}

/// "47h 23m" or "23m"
pub fn fmt_playtime(secs: i64) -> String {
    let secs = secs.max(0);
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    if h > 0 {
        format!("{h}h {m:02}m")
    } else {
        format!("{m}m")
    }
}

/// "47h 23m", "2h" or "45m"
pub fn fmt_playtime_short(secs: i64) -> String {
    let secs = secs.max(0);
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    if h > 0 && m > 0 {
        format!("{h}h {m}m")
    } else if h > 0 {
        format!("{h}h")
    } else {
        format!("{m}m")
    }
}

/// "1h 02m 03s"
pub fn fmt_duration(secs: i64) -> String {
    let secs = secs.max(0);
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h}h {m:02}m {s:02}s")
    } else if m > 0 {
        format!("{m}m {s:02}s")
    } else {
        format!("{s}s")
    }
}

const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const MONTHS_FULL: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub fn month_name(month: u32) -> &'static str {
    let key = MONTHS_FULL.get(month.saturating_sub(1) as usize).copied().unwrap_or("");
    crate::i18n::t(key)
}

pub fn fmt_card_date(opt: &Option<String>) -> String {
    let Some(s) = opt else {
        return crate::i18n::t("Never played").to_string();
    };
    match parse_dt(s) {
        Some(dt) => format!("{:02} {}", dt.day(), crate::i18n::t(MONTHS_SHORT[(dt.month() - 1) as usize])),
        None => s.chars().take(10).collect(),
    }
}

pub fn fmt_last_played(opt: &Option<String>) -> String {
    let Some(s) = opt else {
        return crate::i18n::t("Never played").to_string();
    };
    match parse_dt(s) {
        Some(dt) => format!(
            "{:02} {} {}",
            dt.day(),
            crate::i18n::t(MONTHS_SHORT[(dt.month() - 1) as usize]),
            dt.format("%H:%M")
        ),
        None => s.chars().take(10).collect(),
    }
}

pub fn fmt_day_label(date: &str) -> String {
    // date = "YYYY-MM-DD"
    match NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        Ok(d) => format!(
            "{:02} {} {}",
            d.day(),
            crate::i18n::t(MONTHS_SHORT[(d.month() - 1) as usize]),
            d.year()
        ),
        Err(_) => date.to_string(),
    }
}

pub fn fmt_time_hm(dt: &NaiveDateTime) -> String {
    format!("{:02}:{:02}", dt.hour(), dt.minute())
}

pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    if words.len() >= 2 {
        let a = words[0].chars().next().unwrap_or('?');
        let b = words[1].chars().next().unwrap_or('?');
        format!("{}{}", a.to_uppercase(), b.to_uppercase())
    } else if let Some(w) = words.first() {
        w.chars().take(2).collect::<String>().to_uppercase()
    } else {
        "??".to_string()
    }
}

pub fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
