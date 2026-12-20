use std::fs;
use std::io::Write;
use std::path::Path;
use std::env;
use std::path::PathBuf;
use meta_snapshot::{hash_hex, write_blob};
mod obj_storage;
mod meta_snapshot;

fn sync(current_dir: &Path) -> std::io::Result<()>{
    let reliquary = current_dir.join(".reliquary");
    let dir = reliquary.join("objects");
    std::fs::create_dir_all(&dir)?;
    let meta_dir = reliquary.join("meta");
    std::fs::create_dir_all(&meta_dir)?;
    let mut ignore_file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(reliquary.join("objects").join(".ignore.txt"))?;
    writeln!(ignore_file, "relic")?;
    writeln!(ignore_file, ".vscode")?;
    writeln!(ignore_file, ".reliquary")?;

    for entry in walk(current_dir)? {
        let meta = meta_snapshot::save_snapshot(&entry)?;
        let meta_bytes = bincode::serialize(&meta)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let meta_path = meta_dir.join(hash_hex(&meta_bytes));
        if !meta_path.exists() {
            fs::write(&meta_path, &meta_bytes)?;
        }
        if !meta.is_dir {
            write_blob(&fs::read(&entry)?)?;
        }
    }
    Ok(())
}

fn walk(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d)? {
            let p = entry?.path();
            if p.file_name().map(|n| n == ".reliquary" || n == ".git").unwrap_or(false) {
                continue;
            }
            if p.is_dir() { stack.push(p.clone()); }
            out.push(p);
        }
    }
    Ok(out)
}

fn main(){
    let user_dir = env::current_dir().expect("Could not determine working directory");
    if let Err(e) = sync(&user_dir) {
        eprintln!("init Failed: {e}");
        std::process::exit(1);
    }
}