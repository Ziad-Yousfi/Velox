use std::collections::BTreeMap;
use std::path::Path;

use chrono::{Datelike, Local, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::models::{parse_dt, CombinedStats, Game, LastPlayed, Session, TopGame};

pub struct Database {
    conn: Connection,
}

fn map_game(row: &Row<'_>) -> rusqlite::Result<Game> {
    Ok(Game {
        id: row.get(0)?,
        name: row.get(1)?,
        exe_path: row.get(2)?,
        cover_image_path: row.get(3)?,
        date_added: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
        total_playtime_seconds: row.get::<_, Option<i64>>(5)?.unwrap_or(0),
        last_played: row.get(6)?,
        emblem: row.get::<_, Option<i64>>(7)?.unwrap_or(0),
    })
}

fn map_session(row: &Row<'_>) -> rusqlite::Result<Session> {
    Ok(Session {
        id: row.get(0)?,
        game_id: row.get(1)?,
        start_time: row.get(2)?,
        end_time: row.get(3)?,
        duration_seconds: row.get(4)?,
    })
}

impl Database {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             PRAGMA cache_size=-2000;
             PRAGMA temp_store=MEMORY;",
        )?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS games (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                exe_path TEXT NOT NULL,
                cover_image_path TEXT,
                date_added TEXT DEFAULT (datetime('now'))
            );
            CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                game_id INTEGER NOT NULL,
                start_time TEXT NOT NULL,
                end_time TEXT,
                duration_seconds INTEGER,
                FOREIGN KEY (game_id) REFERENCES games(id)
            );
            CREATE INDEX IF NOT EXISTS idx_sessions_game_id ON sessions(game_id);
            CREATE INDEX IF NOT EXISTS idx_sessions_start_time ON sessions(start_time);
            CREATE INDEX IF NOT EXISTS idx_sessions_game_time ON sessions(game_id, start_time);",
        )?;
        // Migration: Roman emblem assigned to each game (used when there is no cover image).
        let has_emblem = {
            let mut stmt = conn.prepare("PRAGMA table_info(games)")?;
            let cols = stmt.query_map([], |r| r.get::<_, String>(1))?;
            let mut found = false;
            for c in cols {
                if c? == "emblem" {
                    found = true;
                }
            }
            found
        };
        if !has_emblem {
            conn.execute("ALTER TABLE games ADD COLUMN emblem INTEGER", [])?;
        }
        conn.execute("UPDATE games SET emblem = ABS(RANDOM()) % 30 WHERE emblem IS NULL", [])?;
        Ok(Self { conn })
    }

    // ==================== Games ====================

    pub fn add_game(
        &self,
        name: &str,
        exe_path: &str,
        cover_image_path: Option<&str>,
        emblem: i64,
    ) -> rusqlite::Result<i64> {
        self.conn.execute(
            "INSERT INTO games (name, exe_path, cover_image_path, emblem) VALUES (?1, ?2, ?3, ?4)",
            params![name, exe_path, cover_image_path, emblem],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_game(&self, game_id: i64) -> rusqlite::Result<Option<Game>> {
        self.conn
            .query_row(
                "SELECT g.id, g.name, g.exe_path, g.cover_image_path, g.date_added,
                        COALESCE(SUM(s.duration_seconds), 0) as total_playtime,
                        MAX(s.end_time) as last_played, g.emblem
                 FROM games g
                 LEFT JOIN sessions s ON g.id = s.game_id AND s.end_time IS NOT NULL
                 WHERE g.id = ?1
                 GROUP BY g.id",
                params![game_id],
                map_game,
            )
            .optional()
    }

    pub fn get_all_games(&self) -> rusqlite::Result<Vec<Game>> {
        let mut stmt = self.conn.prepare(
            "SELECT g.id, g.name, g.exe_path, g.cover_image_path, g.date_added,
                    COALESCE(SUM(s.duration_seconds), 0) as total_playtime,
                    MAX(s.end_time) as last_played, g.emblem
             FROM games g
             LEFT JOIN sessions s ON g.id = s.game_id AND s.end_time IS NOT NULL
             GROUP BY g.id
             ORDER BY g.name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], map_game)?;
        rows.collect()
    }

    pub fn update_game(
        &self,
        game_id: i64,
        name: &str,
        cover_image_path: Option<&str>,
        exe_path: &str,
        emblem: i64,
    ) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE games SET name = ?1, cover_image_path = ?2, exe_path = ?3, emblem = ?4 WHERE id = ?5",
            params![name, cover_image_path, exe_path, emblem, game_id],
        )?;
        Ok(())
    }

    pub fn delete_game(&self, game_id: i64) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM sessions WHERE game_id = ?1", params![game_id])?;
        self.conn.execute("DELETE FROM games WHERE id = ?1", params![game_id])?;
        Ok(())
    }

    // ==================== Sessions ====================

    pub fn start_session(&self, game_id: i64) -> rusqlite::Result<i64> {
        let now = Local::now().naive_local().format("%Y-%m-%dT%H:%M:%S%.6f").to_string();
        self.conn.execute(
            "INSERT INTO sessions (game_id, start_time) VALUES (?1, ?2)",
            params![game_id, now],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn end_session(&self, session_id: i64) -> rusqlite::Result<()> {
        let start: Option<String> = self
            .conn
            .query_row("SELECT start_time FROM sessions WHERE id = ?1", params![session_id], |r| r.get(0))
            .optional()?;
        let Some(start) = start else { return Ok(()); };
        let end_dt = Local::now().naive_local();
        let duration = parse_dt(&start)
            .map(|s| (end_dt - s).num_seconds().max(0))
            .unwrap_or(0);
        self.conn.execute(
            "UPDATE sessions SET end_time = ?1, duration_seconds = ?2 WHERE id = ?3",
            params![end_dt.format("%Y-%m-%dT%H:%M:%S%.6f").to_string(), duration, session_id],
        )?;
        Ok(())
    }

    pub fn get_active_session(&self, game_id: i64) -> rusqlite::Result<Option<Session>> {
        self.conn
            .query_row(
                "SELECT id, game_id, start_time, end_time, duration_seconds
                 FROM sessions WHERE game_id = ?1 AND end_time IS NULL
                 ORDER BY start_time DESC LIMIT 1",
                params![game_id],
                map_session,
            )
            .optional()
    }

    pub fn get_sessions_for_game(&self, game_id: i64) -> rusqlite::Result<Vec<Session>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, game_id, start_time, end_time, duration_seconds
             FROM sessions WHERE game_id = ?1 AND end_time IS NOT NULL
             ORDER BY start_time DESC",
        )?;
        let rows = stmt.query_map(params![game_id], map_session)?;
        rows.collect()
    }

    pub fn get_sessions_for_day(&self, game_id: i64, date: &str) -> rusqlite::Result<Vec<Session>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, game_id, start_time, end_time, duration_seconds
             FROM sessions
             WHERE game_id = ?1 AND end_time IS NOT NULL AND DATE(start_time) = ?2
             ORDER BY start_time ASC",
        )?;
        let rows = stmt.query_map(params![game_id, date], map_session)?;
        rows.collect()
    }

    pub fn get_game_session_count(&self, game_id: i64) -> rusqlite::Result<i64> {
        self.conn.query_row(
            "SELECT COUNT(*) FROM sessions WHERE game_id = ?1 AND end_time IS NOT NULL",
            params![game_id],
            |r| r.get(0),
        )
    }

    pub fn get_daily_playtime(&self, game_id: i64, days: i64) -> rusqlite::Result<BTreeMap<String, i64>> {
        let today = Local::now().naive_local().date();
        let start = today - chrono::Duration::days(days);
        let mut stmt = self.conn.prepare(
            "SELECT DATE(start_time) as date, SUM(duration_seconds) as total
             FROM sessions
             WHERE game_id = ?1 AND end_time IS NOT NULL
               AND DATE(start_time) >= DATE(?2) AND DATE(start_time) <= DATE(?3)
             GROUP BY DATE(start_time)
             ORDER BY date",
        )?;
        let rows = stmt.query_map(
            params![game_id, start.format("%Y-%m-%d").to_string(), today.format("%Y-%m-%d").to_string()],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<i64>>(1)?.unwrap_or(0))),
        )?;
        let mut map = BTreeMap::new();
        for row in rows {
            let (d, t) = row?;
            map.insert(d, t);
        }
        Ok(map)
    }

    pub fn get_calendar_data(&self, game_id: i64, year: i32, month: u32) -> rusqlite::Result<BTreeMap<u32, i64>> {
        let key = format!("{year:04}-{month:02}");
        let mut stmt = self.conn.prepare(
            "SELECT CAST(strftime('%d', start_time) AS INTEGER) as day,
                    SUM(duration_seconds) as total
             FROM sessions
             WHERE game_id = ?1 AND end_time IS NOT NULL
               AND strftime('%Y-%m', start_time) = ?2
             GROUP BY day",
        )?;
        let rows = stmt.query_map(params![game_id, key], |r| {
            Ok((r.get::<_, i64>(0)? as u32, r.get::<_, Option<i64>>(1)?.unwrap_or(0)))
        })?;
        let mut map = BTreeMap::new();
        for row in rows {
            let (d, t) = row?;
            map.insert(d, t);
        }
        Ok(map)
    }

    pub fn get_combined_stats(&self) -> rusqlite::Result<CombinedStats> {
        let total_games: i64 = self.conn.query_row("SELECT COUNT(*) FROM games", [], |r| r.get(0))?;
        let (total_playtime, total_sessions): (i64, i64) = self.conn.query_row(
            "SELECT COALESCE(SUM(duration_seconds), 0), COUNT(*) FROM sessions WHERE end_time IS NOT NULL",
            [],
            |r| Ok((r.get::<_, Option<i64>>(0)?.unwrap_or(0), r.get(1)?)),
        )?;
        let avg_session = if total_sessions > 0 { total_playtime / total_sessions } else { 0 };

        let top_game: Option<TopGame> = self
            .conn
            .query_row(
                "SELECT g.id, g.name, COALESCE(SUM(s.duration_seconds), 0) as total
                 FROM games g
                 JOIN sessions s ON g.id = s.game_id
                 WHERE s.end_time IS NOT NULL
                 GROUP BY g.id
                 ORDER BY total DESC
                 LIMIT 1",
                [],
                |r| {
                    let secs: i64 = r.get::<_, Option<i64>>(2)?.unwrap_or(0);
                    Ok(TopGame {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        seconds: secs,
                        percentage: 0.0,
                    })
                },
            )
            .optional()?
            .filter(|g| g.seconds > 0)
            .map(|mut g| {
                if total_playtime > 0 {
                    g.percentage = ((g.seconds as f64 / total_playtime as f64) * 1000.0).round() / 10.0;
                }
                g
            });

        let last_played: Option<LastPlayed> = self
            .conn
            .query_row(
                "SELECT s.end_time, g.name
                 FROM sessions s JOIN games g ON s.game_id = g.id
                 WHERE s.end_time IS NOT NULL
                 ORDER BY s.end_time DESC LIMIT 1",
                [],
                |r| {
                    Ok(LastPlayed {
                        time: r.get(0)?,
                        game_name: r.get(1)?,
                    })
                },
            )
            .optional()?;

        Ok(CombinedStats {
            total_games,
            total_playtime_seconds: total_playtime,
            total_sessions,
            avg_session_seconds: avg_session,
            top_game,
            last_played,
        })
    }

    pub fn get_combined_daily_playtime(&self, days: i64) -> rusqlite::Result<BTreeMap<String, i64>> {
        let today = Local::now().naive_local().date();
        let start = today - chrono::Duration::days(days);
        let mut stmt = self.conn.prepare(
            "SELECT DATE(start_time) as date, SUM(duration_seconds) as total
             FROM sessions
             WHERE end_time IS NOT NULL
               AND DATE(start_time) >= DATE(?1) AND DATE(start_time) <= DATE(?2)
             GROUP BY DATE(start_time)
             ORDER BY date",
        )?;
        let rows = stmt.query_map(
            params![start.format("%Y-%m-%d").to_string(), today.format("%Y-%m-%d").to_string()],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<i64>>(1)?.unwrap_or(0))),
        )?;
        let mut map = BTreeMap::new();
        for row in rows {
            let (d, t) = row?;
            map.insert(d, t);
        }
        Ok(map)
    }
}

/// Fill a full list of N days ending today: (YYYY-MM-DD, seconds).
pub fn fill_days(map: &BTreeMap<String, i64>, days: i64) -> Vec<(String, i64)> {
    let today = Local::now().naive_local().date();
    (0..days)
        .rev()
        .map(|offset| {
            let d: NaiveDate = today - chrono::Duration::days(offset);
            let key = d.format("%Y-%m-%d").to_string();
            let val = map.get(&key).copied().unwrap_or(0);
            (key, val)
        })
        .collect()
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let first_next = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
    (first_next - chrono::Duration::days(1)).day()
}
