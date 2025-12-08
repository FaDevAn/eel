use eel_parser::parser::Program;

pub struct NativeModule {
    pub name: String,
    pub program: Program,
}

pub fn get_lib_module(module_path: &[String]) -> Result<NativeModule, String> {
    Err(format!("Unknown lib module: {}", module_path.join(".")))
}