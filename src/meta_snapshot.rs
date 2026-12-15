use crate::Directory_Snapshot;
use std::path::Path;
use std::fs;
use std::io;
use std::time::UNIX_EPOCH;

pub fn save_snapshot(filepath: &Path) -> io::Result<file_meta_data> {
    let meta = fs::metadata(filepath)?;

    let to_ms = lt: std::io::Result<std::time::SystemTime> | {
        t.ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_milis() as u64)
            .unwrap_or(0)
    };

    Ok(file_meta_data {
         name: path.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        size: meta.len(),
        modified_ms: to_ms(meta.modified()),
        is_dir: meta.is_dir(),
    })
}