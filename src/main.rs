use liquid_core::db::Database;
use liquid_core::library::scan_folder;
use std::path::Path;

fn main() -> liquid_core::Result<()> {
    let db = Database::open("player.db")?;
    let music_dir = "/home/evo/Music";
    let added = scan_folder(Path::new(music_dir), &db)?;
    println!("Просканировано и добавлено треков: {added}");
    let tracks = db.get_all_tracks()?;
    for track in tracks {
        println!("[{}] {} — {} ({})", track.id, track.artist, track.title, track.file_path);
    }

    Ok(())
}
