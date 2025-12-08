mod args;

use crate::args::handle_args;
use std::{
    path::PathBuf,
    path::Path,
    env,
    fs,
    process
};

use eel_lexer::lexer::Lexer;
use eel_parser::parser::Parser;
use eel_interpreter::interpreter::Interpreter;


const DEBUG_MODE: bool = false;

/// Entry point for the eel cli application
fn main () {
    let args: Vec<String> = env::args().collect();
    let (program_file_path, program_args) = handle_args(args);

    let base_path = program_file_path.parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    
    let source_code =  match fs::read_to_string(&program_file_path) {
        Ok(code) => code,
        Err(_err) => {
            eprintln!("File not found: {:?}", program_file_path);
            process::exit(1);
        }
    };

    let exit_code = match run_program(&source_code, program_args, base_path) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("{}", err);
            1
        }
    };

    println!("\nProcess exited with code: {}", exit_code);
    process::exit(exit_code);
}


/// Runs the provided program source code with the given arguments
fn run_program(source_code: &str, args: Vec<String>, base_path: PathBuf) -> Result<i32, String> {
    // Run Lexer
    let mut lexer = Lexer::new(source_code);
    let tokens = lexer.tokenize().map_err(|e| format!("{}", e))?;

    if DEBUG_MODE {
        print!("============ Lexer Output ============");
        for token in &tokens {
            println!("{:?}", token.token_type);
        }
    }

    // Run parser
    let mut parser = Parser::new(tokens);
    let program = parser.parse().map_err(|e| format!("{}", e))?;

    if DEBUG_MODE {
        println!("\n\n\n============ Parser Output ============");
        println!("{:#?}", program);
    }

    // Run interpreter
    let mut interpreter = Interpreter::new(base_path);
    let exit_code = interpreter.interpret(program, args).map_err(|e| format!("{}", e))?;

    Ok(exit_code)
}