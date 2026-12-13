use std::fs;
use std::collections::HashMap;


struct file_meta_data {
    size: u64,
    last_write_time: SystemTime,
}

type Directory_Snapshot = HashMap<String, file_meta_data>;


mod object_storage {
    save_snapshot(filepath: &Path, snapshot: &Directory_Snapshot);
}