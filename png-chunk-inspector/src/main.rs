use std::{env, fs};

const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

fn main() {
    let arguments: Vec<String> = env::args().collect();
    if arguments.len() < 2 {
        eprintln!("Usage: cargo run -- <path_to_png>");
        std::process::exit(1);
    }

    let file_name: &str = &arguments[1];

    let data_bytes = fs::read(file_name).expect("Couldnt read the program");

    if data_bytes.len() < 8 || data_bytes[..8] != PNG_SIGNATURE {
        eprintln!("Error: Not a valid PNG file");
        std::process::exit(1);
    }

    let mut cursor: usize = 8;

    //png packets wraps around at 12.
    while cursor + 12 <= data_bytes.len() {
        //find length of the chunk
        let len_in_bytes: [u8; 4] = data_bytes[cursor..cursor + 4]
            .try_into()
            .expect("Failed to read length bytes");
        let len: u32 = u32::from_be_bytes(len_in_bytes);
        let len = usize::try_from(len).expect("Failed to read length");

        // find chunk type
        let chunk_type = &data_bytes[cursor + 4..cursor + 8];
        let chunk_type = str::from_utf8(chunk_type).expect("Failed to read Chunk Type");

        // get chunk data;
        let chunk_bytes = &data_bytes[cursor + 8..cursor + 8 + len];

        //get crc
        let crc_bytes: [u8; 4] = data_bytes[cursor + 8 + len..cursor + 12 + len]
            .try_into()
            .expect("Failed to read CRC data ");
        let crc = u32::from_be_bytes(crc_bytes);

        println!(
            "length: {len} type:{chunk_type} data: {:02X?} crc: {crc}",
            chunk_bytes
        );

        if chunk_type == "IEND" {
            println!("IEND found");
            return;
        }
        cursor += 12 + len;
    }
}
