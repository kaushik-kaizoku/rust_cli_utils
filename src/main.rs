#![allow(dead_code)]
use std::io::{self, Write};

mod echo {
    pub fn run(args: &[&str]) {
        println!("{}", args.join(" "));
    }
}

mod ls {
    use std::fs;

    pub fn run(args: &[&str]) {
        let path = if args.is_empty() { "." } else { args[0] };

        match fs::read_dir(path) {
            Ok(entries) => {
                for entry in entries {
                    if let Ok(e) = entry {
                        print!("{} ", e.file_name().to_string_lossy());
                    }
                }
                println!("")
            }
            Err(e) => eprintln!("ls error: {}", e),
        }
    }
}

mod cat {
    use std::fs;

    pub fn run(args: &[&str]) {
        let path = if args.is_empty() { "." } else { args[0] };

        let contents = fs::read_to_string(path).expect("failed to read the file!");
        println!("{contents}");
    }
}

fn main() {
    loop {
        print!("> ");
        io::stdout().flush().unwrap(); // ensure the prompt prints

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let parts: Vec<&str> = input.split_whitespace().collect();

        if parts.is_empty() {
            continue; // empty input, prompt again
        }

        match parts[0] {
            "exit" | "quit" => {
                println!("Goodbye!");
                break;
            }
            "echo" => {
                // pass everything after the command to echo
                echo::run(&parts[1..]);
            }
            "ls" => {
                ls::run(&parts[1..]);
            }
            "cat" => {
                cat::run(&parts[1..]);
            }
            _ => {
                println!("Not a valid command. Type 'exit' or 'quit' to quit the program.");
            }
        }
    }
}
