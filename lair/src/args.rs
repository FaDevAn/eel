use std::{
    process,
};


/// Handles command line arguments, returning the program file and its arguments
pub fn handle_args(args: Vec<String>) -> Result<(String, String), String> {
    let mut commands = Vec:: new();
    if args.len() == 1 {
        print_help();
    }

    for arg in &args[1..] {
        match arg.as_str() {
            "--help" | "-h" => print_help(),
            "--version" | "-v" => print_version(),
            _ => {
                if arg.starts_with("-") {
                    return Err(format!("Unknown option: {}", arg));
                }
            },
        }
    }

    for arg in &args[1..] {
        if !arg.starts_with("-") {
            commands.push(arg.clone());
        }
    }

    for i in 0..commands.len() {
        let cmd = &commands[i];
        match cmd.as_str() {
            "new" => {
                if commands.len() == 2 {
                    let name = args[i+2].as_str();
                    return Ok(("new".to_string(), name.to_string()));
                }
            }
            "init" => {
                return Ok(("init".to_string(), "".to_string()));
            }
            "run" => {
                return Ok(("run".to_string(), "".to_string()));
            }
            _ => return Err(format!("Unknown command: {}", cmd))
        }
    }

    unreachable!();
}


/// Prints the help message and exits the program
fn print_help() {
    println!("Lair - The Eel package manager");
    println!("--------------------------------------------");
    println!("Usage: lair [options] [command]");
    println!("Options:");
    println!("  --help    / -h    Show this help message");
    println!("  --version / -v    Show version information");
    println!("Commands:");
    println!("  new               Creates a new project");
    println!("  init              Initializes the current directory as a project");
    println!("  run               Runs the project");
    process::exit(0);
}


/// Prints the version information and exits the program
fn print_version() {
    println!("Lair version {}", env!("CARGO_PKG_VERSION"));
    process::exit(0);
}