use std::{env, fs, io};
use std::fs::exists;
use std::io::Read;

fn main() {
    let args: Vec<String> = env::args().collect();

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
    if file.is_empty() {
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

    println!("{}", parser_json(input));
}

fn parser_json(json: String) -> u8 {
    let trimmed = json.trim();
    if trimmed.starts_with("{") && trimmed.ends_with("}") {
        let substring = trimmed[1..trimmed.len() - 2].to_string();
        return parse_object_content(substring.trim())
    }
    1 // wrong format
}

fn parse_object_content(content: &str) -> u8 {
    if content.is_empty() {
        return 0
    }

    // get key value pairs
    let pairs = content.split(",");
    for pair in pairs {
        let key_value = pair.split("\"");
        for kv in key_value {
            println!("{}", kv)
        }

    }

    0
}


fn read_file(file: &str) -> String {
    fs::read_to_string(file)
        .expect("Invalid file name: {file}")
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_empty_json() {
        let json = read_file("tests/step1/valid.json");
        assert_eq!(0, parser_json(json));
    }

    #[test]
    fn test_invalid_empty_json() {
        let json = read_file("tests/step1/invalid.json");
        assert_eq!(1, parser_json(json));
    }

    #[test]
    fn test_valid_string_keys_json() {
        let json = read_file("tests/step2/valid.json");
        assert_eq!(0, parser_json(json));

        let json2 = read_file("tests/step2/valid2.json");
        assert_eq!(0, parser_json(json2));
    }

    #[test]
    fn test_invalid_string_keys_json() {
        let json = read_file("tests/step2/invalid.json");
        assert_eq!(2, parser_json(json));

        let json2 = read_file("tests/step2/invalid2.json");
        assert_eq!(3, parser_json(json2));
    }
}