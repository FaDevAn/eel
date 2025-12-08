use std::{
    fs,
    collections::HashMap,
    path::PathBuf,
};

use eel_parser::parser::Program;

use eel_lexer::lexer::Lexer;
use eel_parser::parser::Parser;

use eel_lib::native_module::{
    get_lib_module,
};

pub struct ModuleLoader {
    loaded_modules: HashMap<String, Program>,
    base_path: PathBuf,
}

impl ModuleLoader {
    pub fn new(base_path: PathBuf) -> Self {
        Self {
            loaded_modules: HashMap::new(),
            base_path,
        }
    }

    pub fn load_module(&mut self, path: &[String]) -> Result<&Program, String> {
        let module_key = path.join(".");
        
        if self.loaded_modules.contains_key(&module_key) {
            return Ok(self.loaded_modules.get(&module_key).unwrap());
        }
        
        let program = if path.len() >= 2 && path[0] == "eel" && path[1] == "lib" {
            let lib_path = &path[2..];
            self.load_lib_module(lib_path)?
        } else {
            let file_path = self.resolve_module_path(path)?;
            
            let source = fs::read_to_string(&file_path)
                .map_err(|e| format!("Failed to read module '{}': {}", module_key, e))?;
            
            let mut lexer = Lexer::new(&source);
            let tokens = lexer.tokenize()
                .map_err(|e| format!("Failed to tokenize module '{}': {}", module_key, e))?;
            
            let mut parser = Parser::new(tokens);
            parser.parse()
                .map_err(|e| format!("Failed to parse module '{}': {}", module_key, e))?
        };
        
        self.loaded_modules.insert(module_key.clone(), program);
        
        let module = self.loaded_modules.get(&module_key).unwrap();
        let import_paths: Vec<_> = module.imports.iter().map(|i| i.path.clone()).collect();
        
        for import_path in import_paths {
            self.load_module(&import_path)?;
        }
        
        Ok(self.loaded_modules.get(&module_key).unwrap())
    }
    
    fn load_lib_module(&self, path: &[String]) -> Result<Program, String> {
        get_lib_module(path)
            .map(|native_module| native_module.program)
    }
    
    fn resolve_module_path(&self, path: &[String]) -> Result<PathBuf, String> {
        if !path.is_empty() && path[0] == "lib" {
            let mut search_path = self.base_path.clone();
            
            for _ in 0..3 {
                let mut file_path = search_path.clone();
                
                for part in path {
                    file_path.push(part);
                }
                
                file_path.set_extension("eel");
                
                if file_path.exists() {
                    return Ok(file_path);
                }
                
                if !search_path.pop() {
                    break;
                }
            }
            
            return Err(format!("Library module not found: lib/{}.eel (searched from {})", 
                path[1..].join("/"), self.base_path.display()));
        }
        
        let mut file_path = self.base_path.clone();
        
        for part in path {
            file_path.push(part);
        }
        
        file_path.set_extension("eel");
        
        if !file_path.exists() {
            return Err(format!("Module file not found: {}", file_path.display()));
        }
        
        Ok(file_path)
    }
    
    pub fn get_module(&self, path: &[String]) -> Option<&Program> {
        let module_key = path.join(".");
        self.loaded_modules.get(&module_key)
    }
    
    pub fn is_exported(&self, module_path: &[String], symbol: &str) -> Result<bool, String> {
        let module = self.get_module(module_path)
            .ok_or_else(|| format!("Module '{}' not loaded", module_path.join(".")))?;
        
        for func in &module.functions {
            if func.name == symbol {
                return Ok(func.is_exported);
            }
        }
        
        for struct_def in &module.structs {
            if struct_def.name == symbol {
                return Ok(struct_def.is_exported);
            }
        }
        
        for global in &module.globals {
            if global.name == symbol {
                return Ok(global.is_exported);
            }
        }
        
        Err(format!("Symbol '{}' not found in module '{}'", symbol, module_path.join(".")))
    }
}