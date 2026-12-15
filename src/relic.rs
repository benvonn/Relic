use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::env;
mod obj_storage;
mod meta_snapshot;
use obj_storage::Directory_Snapshot;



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
    let snapshot:  Directory_Snapshot = HashMap::new();
    meta_snapshot::save_snapshot(Path::new(".reliquary"), &snapshot);

    if let Err(e) = sync(&user_dir) {
        eprintln!("init Failed: {e}");
        std::process::exit(1);
    }
}
