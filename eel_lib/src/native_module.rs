use eel_parser::parser::Program;

use crate::io;

pub struct NativeModule {
    pub name: String,
    pub program: Program,
}

pub fn get_lib_module(module_path: &[String]) -> Result<NativeModule, String> {
    if module_path.len() == 1 && module_path[0] == "io" {
        io::get_module()
    }
    else {
        Err(format!("Unknown lib module: {}", module_path.join(".")))
    }
}