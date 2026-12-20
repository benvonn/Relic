use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileMetaData {
    pub name: String,
    pub size: u64,
    pub modified_ms: u64,
    pub is_dir: bool,
    pub blob_id: String,
}

pub type DirectorySnapshot = HashMap<String, FileMetaData>;