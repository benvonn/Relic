use std::collections::HashMap;
use std::time::SystemTime;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct file_meta_data {
    pub size: u64,
    pub created_time: SystemTime,
    pub last_modified_time: SystemTime,
    pub is_dir: bool

}

pub type Directory_Snapshot = HashMap<String, file_meta_data>;