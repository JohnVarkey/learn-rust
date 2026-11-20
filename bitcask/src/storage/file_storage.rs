use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Error, Read, Seek, SeekFrom};
use std::os::unix::fs::FileExt;

use crate::storage::record::Record;

pub struct FileStorage {
    file: File,
    file_offset_map: HashMap<String, u64>,
}

impl FileStorage {
    pub fn open(path: &str) -> Result<FileStorage, Error> {
        let file_result = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path);

        match file_result {
            Ok(file) => Ok(Self {
                file,
                file_offset_map: HashMap::new(),
            }),
            Err(err) => Err(err),
        }
    }

    pub fn init(&self) {}

    pub fn upsert(&mut self, record: &Record) -> io::Result<()> {
        let key = record.key.to_owned();
        let offset = self.file.seek(io::SeekFrom::End(0))?;
        let record = get_record_bytes(record);

        self.file
            .write_all_at(&record, offset)
            .expect("Error Saving Value");
        self.file_offset_map.insert(key, offset);
        Ok(())
    }

    pub fn get(&mut self, key: String) -> Option<Record> {
        let does_exist = self.file_offset_map.contains_key(&key);
        if !does_exist {
            return None;
        }

        let offset = self.file_offset_map.get(&key)?;
        self.get_record_at(*offset)
    }

    fn get_record_at(&mut self, offset: u64) -> Option<Record> {
        let mut is_deleted = [0u8; 1];
        self.file
            .seek(SeekFrom::Start(offset))
            .expect("Error reading");
        self.file
            .read_exact(&mut is_deleted)
            .expect("Error reading");
        let is_deleted = is_deleted[0] == 0x00;

        let mut key_length = [0u8; 4];
        self.file //no need to seek here since read_exact moves the pointer as well
            .read_exact(&mut key_length)
            .expect("Error reading");
        let key_length = u32::from_be_bytes(key_length) as usize;

        let mut key = vec![0u8; key_length];
        self.file.read_exact(&mut key).expect("Error reading");
        let key = String::from_utf8(key).expect("Error reading");

        let mut value_length = [0u8; 4];
        self.file
            .read_exact(&mut value_length)
            .expect("Error reading");
        let value_length = u32::from_be_bytes(value_length) as usize;

        let mut value = vec![0u8; value_length];
        self.file.read_exact(&mut value).expect("Error reading");
        let value = String::from_utf8(value).expect("Error reading");

        Some(Record::new(key, value, is_deleted))
    }
}

// [is_deleted(1b)|key_length(4B)|key|val_len(4B)|val]
fn get_record_bytes(record: &Record) -> Vec<u8> {
    let mut bytes_vector: Vec<u8> = Vec::new();

    if record.is_deleted {
        bytes_vector.push(0x01);
    } else {
        bytes_vector.push(0x00);
    }

    add_string_to_byte_vec(&mut bytes_vector, &record.key);
    add_string_to_byte_vec(&mut bytes_vector, &record.value);

    bytes_vector
}

fn add_string_to_byte_vec(bytes_vec: &mut Vec<u8>, str_val: &str) {
    let as_bytes = str_val.as_bytes();
    let len = &(as_bytes.len() as u32).to_be_bytes();

    bytes_vec.extend_from_slice(len);
    bytes_vec.extend_from_slice(as_bytes);
}
