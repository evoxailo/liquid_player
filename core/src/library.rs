use std::path::Path;
use std::fs;
use crate::db::Database;
use crate::{Error, Result};

pub fn scan_folder(dir: &Path, db: &Database) -> Result<usize> {
    let mut count = 0;
    for entry in fs::read_dir(dir).map_err(|e| Error::FileSystem(e.to_string()))? {
        let entry = entry.map_err(|e| Error::FileSystem(e.to_string()))?;
        let path = entry.path();
        if path.is_dir() {
            count += scan_folder(&path, db)?;
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if ["mp3", "flac", "ogg", "wav"].contains(&ext) {
                if let Some(path_str) = path.to_str() {
                    db.add_track("Unknown", "Unknown", path_str)?;
                    count += 1;
                }
            }
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_scan_folder() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("song.mp3"), b"fake").unwrap();
        fs::write(dir.path().join("readme.txt"), b"text").unwrap();

        let db = Database::open(":memory:").unwrap();
        let count = scan_folder(dir.path(), &db).unwrap();
        assert_eq!(count, 1);

        let tracks = db.get_all_tracks().unwrap();
        assert_eq!(tracks.len(), 1);
    }
}
