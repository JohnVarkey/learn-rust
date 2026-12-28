// mod parsemath;

use rand::prelude::*;
// use std::io;

fn main() {
    let randomnumber = {
        let rand = rand::rng().random_range(0..=100);
        rand + 1
    };
    println!("{randomnumber}");
}
