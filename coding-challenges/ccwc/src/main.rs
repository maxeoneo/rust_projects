use std::{env, io};
use std::fs;
use std::fs::exists;
use std::io::Read;

fn main() {
    let args: Vec<String> = env::args().collect();

    let default_modes= vec!["-c", "-w", "-l"];
    let mut modes: Vec<&str> = Vec::new();
    let mut file = "";

    for index in 1..args.len() {
        let arg = &args[index];
        if arg.starts_with("-") {
            modes.push(arg);
        } else {
            file = arg;
        }
    }

    let mut input = String::new();
    if file.is_empty()  {
        io::stdin().read_to_string(&mut input)
            .expect("Failed to read");
    } else {
        if !exists(file).unwrap() {
            println!("File not found");
            return;
        } else {
            input = read_file(file)
        }
    }

    if modes.len() == 0 {
        modes = default_modes;
    }

    let content = input.as_str();

    let mut results: Vec<usize> = Vec::new();
    for mode in modes {
        match mode.as_ref() {
            "-c" => results.push(count_bytes(content)),
            "-l" => results.push(count_lines(content)),
            "-w" => results.push(count_words(content)),
            "-m" => results.push(count_chars(content)),
            other => println!("unknown command: {}", other),
        }
    }
    results.reverse();

    for result in results {
        print!(" {:>7}", result);
    }
    println!(" {}", file);
}

fn read_file(file: &str) -> String {
    fs::read_to_string(file)
        .expect("Invalid file name: {file}")
}

fn count_bytes(content: &str) -> usize {
    content.as_bytes().len()
}

fn count_lines(content: &str) -> usize {
    content.lines().count()
}

fn count_words(content: &str) -> usize {
    content.split_whitespace().collect::<Vec<&str>>().len()
}

fn count_chars(content: &str) -> usize {
    content.chars().count()
}
