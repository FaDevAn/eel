use std::{
    process,
    path::PathBuf,
};


/// Handles command line arguments, returning the program file and its arguments
pub fn handle_args(args: Vec<String>) -> (PathBuf, Vec<String>) {
    let mut program_file = String::new();
    let mut program_args: Vec<String> = Vec::new();
    let mut program_found = false;

    if args.len() == 1 {
        print_help();
    }

    for arg in args.iter().skip(1) {
        if !program_found {
            match arg.as_str() {
                "--help"    | "-h" => print_help(),
                "--version" | "-v" => print_version(),
                _ => {
                    if !arg.starts_with("-") {
                        program_file = arg.clone();
                        program_found = true;
                    } else {
                        println!("Unknown Argument: \"{}\"", arg);
                        process::exit(1);
                    }
                }
            }
        }
        else {
            program_args.push(arg.clone());
        }
    }

    (PathBuf::from(program_file), program_args)
}


/// Prints the help message and exits the program
fn print_help() {
    println!("EEL CLI - help page");
    println!("--------------------------------------------");
    println!("Usage: eel [options] <program_file>");
    println!("Options:");
    println!("  --help    / -h    Show this help message");
    println!("  --version / -v    Show version information");
    process::exit(0);
}


/// Prints the version information and exits the program
fn print_version() {
    println!("EEL CLI version {}", env!("CARGO_PKG_VERSION"));
    process::exit(0);
}