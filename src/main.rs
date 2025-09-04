#![allow(dead_code)]
use std::io::{self, Write};

mod echo {
    pub fn run(args: &[&str]) {
        println!("{}", args.join(" "));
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
            _ => {
                println!("Not a valid command. Type 'exit' or 'quit' to quit the program.");
            }
        }
    }
}
