use std::{
    collections::HashMap, fs::{self, File, OpenOptions}, io::Write, process::{
        Command,
        Stdio,
    }
};

fn write_main_file(main_file: File) -> Result<(), std::io::Error> {
    writeln!(&main_file, "fn main: int32(args: string[]) {{\n\tprintln(\"Hello, World!\");\n\tret 0;\n}}")?;
    Ok(())
}

fn write_config_file(config_file: File) -> Result<(), std::io::Error> {
    writeln!(&config_file, "main_file = src/main.eel")?;
    Ok(())
}

fn read_config(config_file: &str) -> Result<HashMap<String, String>, std::io::Error> {
    let mut map = HashMap::new();

    let contents = fs::read_to_string(config_file)?;
    for line in contents.lines() {
        let parts: Vec<&str> = line.splitn(2, '=').collect();
        if parts.len() == 2 {
            let key = parts[0].trim().to_string();
            let value = parts[1].trim().to_string();
            map.insert(key, value);
        }
    }
    Ok(map)
}

pub fn new_project(name: &str) -> Result<(), std::io::Error> {
    fs::create_dir_all(format!("{}/src", name))?;

    let main_file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(false)
        .open(format!("{name}/src/main.eel"))?;

    let config_file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(false)
        .open(format!("{name}/lair.toml"))?;

    write_main_file(main_file)?;
    write_config_file(config_file)?;

    Ok(())
}

pub fn init_project() -> Result<(), std::io::Error> {
    fs::create_dir_all("src")?;

    let main_file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(false)
        .open(format!("src/main.eel"))?;

    let config_file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(false)
        .open(format!("lair.toml"))?;
    
    write_main_file(main_file)?;
    write_config_file(config_file)?;

    Ok(())
}

pub fn run_project() -> Result<(), std::io::Error> {
    let config = read_config("lair.toml")?;
    let main_file = config.get("main_file").ok_or(std::io::Error::new(std::io::ErrorKind::NotFound, "main_file not found in config"))?;

    let mut child = Command::new("eel")
        .arg(main_file)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()?;

    let status = child.wait()?;
    if !status.success() {
        return Err(std::io::Error::new(std::io::ErrorKind::Other, "Failed to run project"));
    }
    else {
        println!("-----------------------------------------\nProgram exited with code 0");
    }



    Ok(())
}