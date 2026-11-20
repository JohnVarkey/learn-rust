use crate::storage::file_storage::FileStorage;
use crate::storage::record::Record;

pub struct BitcaskEngine {
    file_storage: FileStorage,
}

impl BitcaskEngine {
    pub fn new() -> Self {
        let file_storage = FileStorage::open("data.db").expect("Err occured while Opening File");
        file_storage.init();
        Self { file_storage }
    }

    pub fn set(&mut self, key: &str, value: String) {
        let record = Record::new(key.to_string(), value, false);
        self.file_storage.upsert(&record);
    }

    pub fn get(&mut self, key: &str) -> Option<Record> {
        self.file_storage.get(key.to_string())
    }
}
