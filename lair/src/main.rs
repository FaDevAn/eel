mod args;
mod file_handler;

use std::env;

use crate::args::handle_args;

fn main() {
    let args: Vec<String> = env::args().collect();
    let (command, name) = match handle_args(args) {
        Ok((cmd, name)) => (cmd, name),
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    };

    match command.as_str() {
        "new" => {
            println!("  Creating Eel project '{}'", name);
            match file_handler::new_project(&name) {
                Ok(_) => println!("  Project '{}' created successfully.", name),
                Err(e) => eprintln!("  Error creating project '{}': {}", name, e),
            }
            
        }
        "init" => {
            println!("  Creating Eel project in current directory");
            match file_handler::init_project() {
                Ok(_) => println!("  Project initialized successfully."),
                Err(e) => eprintln!("  Error initializing project: {}", e),
            }
            
        }
        "run" => {
            println!("  Running project\n-----------------------------------------");
            match file_handler::run_project() {
                Ok(_) => println!(),
                Err(e) => eprintln!("  Error running project: {}", e),
            }
        }
        _ => unreachable!()
    }
}