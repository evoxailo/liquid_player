use rusqlite::{Connection, params};
use std::path::Path;
use crate::{Error, Result};


#[derive(Debug, Clone)]
pub struct Track {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub file_path: String,
}


pub struct Database {
    conn: Connection,
}

impl Database {

    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)
            .map_err(|e| Error::Database(e.to_string()))?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS tracks (
                id        INTEGER PRIMARY KEY AUTOINCREMENT,
                title     TEXT NOT NULL,
                artist    TEXT NOT NULL,
                file_path TEXT NOT NULL UNIQUE
            )",
            [],
        )
        .map_err(|e| Error::Database(e.to_string()))?;

        Ok(Self { conn })
    }

  
    pub fn add_track(&self, title: &str, artist: &str, file_path: &str) -> Result<()> {
        self.conn
            .execute(
                "INSERT OR IGNORE INTO tracks (title, artist, file_path) VALUES (?1, ?2, ?3)",
                params![title, artist, file_path],
            )
            .map_err(|e| Error::Database(e.to_string()))?;

        Ok(())
    }

    pub fn get_all_tracks(&self) -> Result<Vec<Track>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, artist, file_path FROM tracks")
            .map_err(|e| Error::Database(e.to_string()))?;

        let rows = stmt
            .query_map([], |row| {
                Ok(Track {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    artist: row.get(2)?,
                    file_path: row.get(3)?,
                })
            })
            .map_err(|e| Error::Database(e.to_string()))?;

        let mut tracks = Vec::new();
        for track in rows {
            tracks.push(track.map_err(|e| Error::Database(e.to_string()))?);
        }

        Ok(tracks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_read_track() {
        let db = Database::open(":memory:").unwrap();
        db.add_track("Test Song", "Cool Artist", "/music/test.mp3").unwrap();

        let tracks = db.get_all_tracks().unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "Test Song");
    }
}
