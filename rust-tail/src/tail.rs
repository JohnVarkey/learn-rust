use std::{
    collections::VecDeque,
    error::Error,
    fs::File,
    io::{BufRead, BufReader, Read, Seek, SeekFrom},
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
    let mut current_position = br.stream_position()?;

    loop {
        sleep(Duration::from_millis(500));
        let new_length = br.get_ref().metadata()?.len();

        if (current_position == new_length) {
            continue;
        }

        //read from begining because of truncation
        if current_position > new_length {
            eprintln!("File has been Trucated. Starting From Begining");
            br.seek(SeekFrom::Start(0))?;
        }

        br.read_to_end(&mut content)?;
        print!("{}", String::from_utf8_lossy(&content));
        current_position = br.stream_position()?;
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
        queue.push_back(content);
        if queue.len() > lines_to_print {
            queue.pop_front();
        }
    }

    for line in &queue {
        print!("{line}");
    }

    Ok(())
}
