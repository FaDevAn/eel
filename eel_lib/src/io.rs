use std::{
    fs
};

use crate::native_module::NativeModule;

use eel_parser::parser::{
    Program,
};

use eel_parser::structs:: {
    StructDefinition,
    DataMember,
    StructMethod,
    Parameter,
};

use eel_parser::enums::{
    Type,
    PropertyAccessor,
};

pub struct File {
    path: String,
}

impl File {
    pub fn new(path: String) -> Result<Self, String> {
        if !std::path::Path::new(&path).exists() {
            return Err(format!("File not found: {}", path));
        }
        Ok(File { path })
    }

    pub fn read_lines(&self) -> Result<Vec<String>, String> {
        fs::read_to_string(&self.path)
            .map(|content| {
                content.lines()
                    .map(|s| s.to_string())
                    .collect()
            })
            .map_err(|_| format!("Failed to read file {}", self.path))
    }
}

pub fn get_module() -> Result<NativeModule, String> {
    let mut structs = Vec::new();
    let file_struct = StructDefinition {
        is_exported: true,
        name: "IO::File".to_string(),
        type_parameters: vec![],
        data_members: vec![
            DataMember {
                name: "path".to_string(),
                member_type: Type::String,
                default_value: None,
                accessors: vec![PropertyAccessor::Get],
            }
        ],
        methods: vec![
            StructMethod {
                is_exported: true,
                is_default_constructor: false,
                name: "IO::File".to_string(),
                return_type: Type::Void,
                parameters: vec![
                    Parameter {
                        name: "path".to_string(),
                        param_type: Type::String,
                    }
                ],
                body: vec![],
            },
            StructMethod {
                is_exported: true,
                is_default_constructor: false,
                name: "readLines".to_string(),
                return_type: Type::Array(Box::new(Type::String)),
                parameters: vec![],
                body: vec![],
            }
        ],
        operators: vec![],
        converters: vec![],
    };
    
    structs.push(file_struct);
    
    let program = Program {
        imports: vec![],
        globals: vec![],
        functions: vec![],
        structs,
    };
    
    Ok(NativeModule {
        name: "io".to_string(),
        program,
    })
}