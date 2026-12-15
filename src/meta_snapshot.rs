use crate::Directory_Snapshot;
use std::path::Path;

pub fn save_snapshot(filepath: &Path, snapshot: &Directory_Snapshot) {
    if filepath.parent().is_some() {
        println!("{filepath:?} ({} entries)", snapshot.len());
    } else {
        println!("no file path");
    }
}