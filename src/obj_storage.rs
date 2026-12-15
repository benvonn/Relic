use std::collections::HashMap;
use std::time::SystemTime;

pub struct file_meta_data {
    pub size: u64,
    pub last_write_time: SystemTime,
}

pub type Directory_Snapshot = HashMap<String, file_meta_data>;