use crate::obj_storage::DirectorySnapshot;
use crate::obj_storage::FileMetaData;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::fs;
use std::io;
use std::time::UNIX_EPOCH;
use std::io::Write;

pub fn write_blob(bytes: &[u8]) -> io::Result<String> {
    let mut body = format!("blob {}\0", bytes.len()).into_bytes();
    body.extend_from_slice(bytes);

    let id = hex::encode(&Sha256::digest(&body)[..]);   // or Sha1
    let dir = format!(".reliquary/objects/{}", &id[..2]);
    let path = format!("{}/{}", dir, &id[2..]);

    if !Path::new(&path).exists() {
        fs::create_dir_all(&dir)?;
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(&body)?;
        fs::write(&path, enc.finish()?)?;
    }
    Ok(id)
}

pub fn save_snapshot(filepath: &Path) -> io::Result<FileMetaData> {
    let meta = fs::metadata(filepath)?;

    let to_ms = |t: std::io::Result<std::time::SystemTime>| {
        t.ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    };
    let blob_id = if meta.is_dir() {
        String::new()
    } else {
        let content = fs::read(filepath)?;
        blob_id(&content)
    };

    Ok(FileMetaData {
        name: filepath
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        size: meta.len(),
        modified_ms: to_ms(meta.modified()),
        is_dir: meta.is_dir(),
        blob_id,
    })
}

pub fn hash_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(&h.finalize()[..])
}
pub fn blob_id(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("blob {}\0", bytes.len()).as_bytes());
    hasher.update(bytes);
    hex::encode(&hasher.finalize()[..])
}