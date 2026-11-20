use crate::bitcask_engine::BitcaskEngine;

mod bitcask_engine;
mod storage;

fn main() {
    let mut engine = BitcaskEngine::new();

    loop {
        let mut input = String::new();

        println!("Select Operation: 1-> set, 2-> get");

        std::io::stdin()
            .read_line(&mut input)
            .expect("cant get input");

        let operation = input.trim().parse().expect("couldnt parse the input");

        match operation {
            1 => set(&mut engine),
            2 => get(&mut engine),
            _ => eprintln!("Err: Unknown Operation"),
        }
    }
}

fn set(bitcask_engine: &mut BitcaskEngine) {
    println!("Enter Key");
    let mut key = String::new();
    std::io::stdin()
        .read_line(&mut key)
        .expect("Err while reading key");

    println!("Enter Value");
    let mut value = String::new();
    std::io::stdin()
        .read_line(&mut value)
        .expect("Err while reading value");

    bitcask_engine.set(&key, value);
}

fn get(bitcask_engine: &mut BitcaskEngine) {
    println!("Enter Key");
    let mut key = String::new();
    std::io::stdin()
        .read_line(&mut key)
        .expect("Err while reading key");

    let record = bitcask_engine.get(&key);
    match record {
        Some(record) => println!("{:?}", record.get_value()),
        None => eprintln!("err"),
    }
}
