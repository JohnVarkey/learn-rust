use std::string;

pub struct Record {
    pub(super) is_deleted: bool,
    // expires_at: u64,
    pub(super) key: String,
    pub(super) value: String,
}

impl Record {
    pub fn new(key: String, value: String, is_deleted: bool) -> Self {
        Self {
            key,
            value,
            is_deleted,
        }
    }

    pub fn get_value(&self) -> &String {
        &self.value
    }
}
