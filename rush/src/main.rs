use std::env;
use std::io::{
    stdin,
    stdout,
    Write
};
use std::process::{
    Command,
    Stdio
};

fn main() {
    
    loop {
        let pwd = env::current_dir().expect("Current dir not found");
        print!("{}# ", pwd.display());
        stdout().flush().expect("Failed to flush stdout");
        
        let mut input = String::new();
        stdin().read_line(&mut input).expect("Failed to read input");
        
        let input = input.trim();
        
        if input.is_empty() {
            continue; // Ignore empty input
        }
        if input == "exit" {
            break; // Exit the shell
        }

        let mut words = input.split_whitespace();
        let cmd = words.next().expect("No command specified");

        let output = Command::new(&cmd)
            .args(words)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .output()
            .expect("Failed to execute command");

        if !output.status.success() {
            eprintln!("Error: Command failed with {:?}", output.status.code());
        }
    }
}
