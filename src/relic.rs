use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::env;
mod obj_storage;
mod meta_snapshot;
use obj_storage::DirectorySnapshot;
use meta_snapshot::hash_hex;


fn sync(current_dir: &Path) -> std::io::Result<()>{
    let reliquary = current_dir.join(".reliquary");
    let dir = reliquary.join("objects");
    std::fs::create_dir_all(&dir)?;
    let mut ignore_file = std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(".reliquary/objects/.ignore.txt")?;
    writeln!(ignore_file, "relic")?;
    writeln!(ignore_file, ".vscode")?;
    writeln!(ignore_file, ".reliquary")?;

    let meta = meta_snapshot::save_snapshot(&reliquary)?;
    let bytes = bincode::serialize(&meta)
        .map_err(|e|
        std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let hash = hash_hex(&bytes);
    let path = dir.join(&hash);

    if !path.exists(){
        std::fs::write(&path, &bytes)?;
    }

    Ok(())
}

fn main(){
    let user_dir = env::current_dir().expect("Could not determine working directory");
    if let Err(e) = sync(&user_dir) {
        eprintln!("init Failed: {e}");
        std::process::exit(1);
    }


}
