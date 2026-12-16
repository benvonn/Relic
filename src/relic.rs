use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::env;
mod obj_storage;
mod meta_snapshot;
use obj_storage::DirectorySnapshot;



fn sync(current_dir: &Path) -> std::io::Result<()>{
    let dir = current_dir.join(".reliquary").join("objects");
    std::fs::create_dir_all(&dir)?;
    let mut ignore_file = std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(".reliquary/objects/.ignore.txt")?;
    writeln!(ignore_file, "relic")?;
    writeln!(ignore_file, ".vscode")?;
    writeln!(ignore_file, ".reliquary")?;

    Ok(())
}

fn main(){
    let user_dir = env::current_dir().expect("Could not determine working directory");
    if let Err(e) = sync(&user_dir) {
        eprintln!("init Failed: {e}");
        std::process::exit(1);
    }

    let snapshot_path = Path::new(".reliquary");
    match meta_snapshot::save_snapshot(snapshot_path) {
        Ok(meta) => {
            println!("{meta:?}");
            // actually persist it
            let bytes = bincode::serialize(&meta).expect("serialize failed");
            if let Err(e) = std::fs::write(".reliquary/objects/.reliquary.meta", bytes) {
                eprintln!("failed to write snapshot: {e}");
            }
        }
        Err(e) => eprintln!("snapshot failed: {e}"),
    }


}
