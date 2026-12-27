use std::{
    collections::VecDeque,
    error::Error,
    fs::File,
    io::{BufRead, BufReader, Read},
    thread::sleep,
    time::Duration,
};

use crate::tail_arguments::TailArguments;

pub fn run(args: TailArguments) -> Result<(), Box<dyn Error>> {
    let path = args.path();
    let file = File::open(path)?;
    let mut br = BufReader::new(file);
    find_and_print_file_content(&mut br, args.lines_to_print())?;
    if args.should_follow() {
        follow(&mut br)?;
    }

    Ok(())
}

fn follow(br: &mut BufReader<File>) -> Result<(), Box<dyn Error>> {
    let mut content = Vec::new();
    loop {
        sleep(Duration::from_millis(500));
        br.read_to_end(&mut content)?;
        print!("{}", String::from_utf8_lossy(&content));
        content.clear();
    }
}

fn find_and_print_file_content(
    br: &mut BufReader<File>,
    lines_to_print: usize,
) -> Result<(), Box<dyn Error>> {
    let mut queue: VecDeque<String> = VecDeque::with_capacity(lines_to_print);
    loop {
        let mut content = String::new();
        let bytes_read = br.read_line(&mut content)?;
        if bytes_read == 0 {
            break;
        }
        queue.push_back(content.clone());
        if queue.len() > lines_to_print {
            queue.pop_front();
        }
    }

    for line in &queue {
        print!("{line}");
    }

    Ok(())
}
