use crate::obj_storage::DirectorySnapshot;
use crate::obj_storage::FileMetaData;
use std::path::Path;
use std::fs;
use std::io;
use std::time::UNIX_EPOCH;

pub fn save_snapshot(filepath: &Path) -> io::Result<FileMetaData> {
    let meta = fs::metadata(filepath)?;

    let to_ms = |t: std::io::Result<std::time::SystemTime> | {
        t.ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    };

    Ok(FileMetaData {
         name: filepath
             .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        size: meta.len(),
        modified_ms: to_ms(meta.modified()),
        is_dir: meta.is_dir(),
    })
}