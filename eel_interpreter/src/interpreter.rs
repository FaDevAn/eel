use eel_runtime::{  
    environment::Environment,
    value::Value,
};

use std::{
    any::Any,
    collections::HashMap, path::PathBuf,
    rc::Rc,
    cell::RefCell,
};

use eel_parser::structs::{
    FunctionDefinition,
    StructDefinition,
    ImportStatement,
    GlobalVariable,
};

use eel_parser::enums::{
    ImportItem,
    Expression,
    FormatPart,
    Type,
    Statement,
    CompoundOperator,
    BinaryOperator,
    UnaryOperator,
};

use eel_lib;

use eel_parser::parser::Program;

use crate::builtins;

use eel_module_loader::module_loader::ModuleLoader;

pub struct Interpreter {
    environment: Environment,
    functions: HashMap<String, FunctionDefinition>,
    structs: HashMap<String, StructDefinition>,
    current_struct_instance: Option<HashMap<String, Value>>,
    current_struct_name: Option<String>,
    module_loader: ModuleLoader,
    native_instances: HashMap<usize, Box<dyn Any>>,
    next_native_id: usize,
}

impl Interpreter {
    pub fn new(base_path: PathBuf) -> Self {
        Interpreter {
            environment: Environment::new(),
            functions: HashMap::new(),
            structs: HashMap::new(),
            current_struct_instance: None,
            current_struct_name: None,
            module_loader: ModuleLoader::new(base_path),
            native_instances: HashMap::new(),
            next_native_id: 0,
        }
    }
    
    pub fn interpret(&mut self, program: Program, program_args: Vec<String>) -> Result<i32, String> {
        for import in &program.imports {
            self.process_import(import)?;
        }
        
        for global in &program.globals {
            self.initialize_global(global)?;
        }
        
        for struct_def in program.structs {
            self.structs.insert(struct_def.name.clone(), struct_def);
        }
        
        for function in program.functions {
            self.functions.insert(function.name.clone(), function);
        }
        
        if let Some(main_func) = self.functions.get("main").cloned() {
            let arguments = if main_func.parameters.is_empty() {
                vec![]
            } else {
                let args: Vec<Value> = program_args
                    .into_iter()
                    .map(|s| Value::String(s))
                    .collect();
                let args_array = Value::Array(Rc::new(RefCell::new(args)));
                vec![args_array]
            };
            
            let result = self.execute_function_with_args(&main_func, arguments)?;
            
            match result {
                Value::Int32(exit_code) => Ok(exit_code),
                Value::Int8(exit_code) => Ok(exit_code as i32),
                Value::Int16(exit_code) => Ok(exit_code as i32),
                Value::Int64(exit_code) => Ok(exit_code as i32),
                Value::Int128(exit_code) => Ok(exit_code as i32),
                Value::Void => Ok(0),
                _ => Err(format!("Main function must return an integer or void, got {:?}", result)),
            }
        } else {
            Err("No main function found".to_string())
        }
    }
    
    fn execute_function_with_args(&mut self, function: &FunctionDefinition, arguments: Vec<Value>) -> Result<Value, String> {
        if arguments.len() != function.parameters.len() {
            return Err(format!(
                "Function '{}' expects {} arguments, got {}",
                function.name,
                function.parameters.len(),
                arguments.len()
            ));
        }
        
        self.environment.push_scope();
        
        for (param, arg_value) in function.parameters.iter().zip(arguments.iter()) {
            self.environment.define(param.name.clone(), arg_value.clone());
        }
        
        let mut result = Value::Void;
        let mut has_returned = false;
        
        for statement in &function.body {
            match self.execute_statement(statement)? {
                ControlFlow::None => {}
                ControlFlow::Return(value) => {
                    result = value;
                    has_returned = true;
                    break;
                }
                ControlFlow::Break => {
                    return Err("'break' statement outside of loop".to_string());
                }
                ControlFlow::Continue => {
                    return Err("'continue' statement outside of loop".to_string());
                }
            }
        }
        
        self.environment.pop_scope();
        
        use Type;
        if !matches!(function.return_type, Type::Void) && !has_returned {
            return Err(format!(
                "Function '{}' must return a value of type {:?}",
                function.name, function.return_type
            ));
        }
        
        Ok(result)
    }
    
    fn process_import(&mut self, import: &ImportStatement) -> Result<(), String> {
        let module = self.module_loader.load_module(&import.path)?;
        let module_imports = module.imports.clone();
        let functions = module.functions.clone();
        let structs = module.structs.clone();
        let globals = module.globals.clone();
        
        for module_import in &module_imports {
            self.process_import(module_import)?;
        }
        
        match &import.items {
            ImportItem::Wildcard => {
                for func in &functions {
                    if func.is_exported {
                        self.functions.insert(func.name.clone(), func.clone());
                    }
                }
                
                for struct_def in &structs {
                    if struct_def.is_exported {
                        self.structs.insert(struct_def.name.clone(), struct_def.clone());
                    }
                }
                
                for global in &globals {
                    if global.is_exported {
                        let value = self.evaluate_expression(&global.value)?;
                        self.environment.define(global.name.clone(), value);
                    }
                }
            }
            ImportItem::Specific(items) => {
                for item_name in items {
                    let mut found = false;
                    
                    for func in &functions {
                        if &func.name == item_name {
                            if !func.is_exported {
                                return Err(format!("Function '{}' is not exported from module '{}'", 
                                    item_name, import.path.join(".")));
                            }
                            self.functions.insert(func.name.clone(), func.clone());
                            found = true;
                            break;
                        }
                    }
                    
                    if !found {
                        for struct_def in &structs {
                            if &struct_def.name == item_name {
                                if !struct_def.is_exported {
                                    return Err(format!("Struct '{}' is not exported from module '{}'", 
                                        item_name, import.path.join(".")));
                                }
                                self.structs.insert(struct_def.name.clone(), struct_def.clone());
                                found = true;
                                break;
                            }
                        }
                    }
                    
                    if !found {
                        for global in &globals {
                            if &global.name == item_name {
                                if !global.is_exported {
                                    return Err(format!("Variable '{}' is not exported from module '{}'", 
                                        item_name, import.path.join(".")));
                                }
                                let value = self.evaluate_expression(&global.value)?;
                                self.environment.define(global.name.clone(), value);
                                found = true;
                                break;
                            }
                        }
                    }
                    
                    if !found {
                        return Err(format!("Symbol '{}' not found in module '{}'", 
                            item_name, import.path.join(".")));
                    }
                }
            }
            ImportItem::Single(item_name) => {
                let mut found = false;
                
                for func in &functions {
                    if &func.name == item_name {
                        if !func.is_exported {
                            return Err(format!("Function '{}' is not exported from module '{}'", 
                                item_name, import.path.join(".")));
                        }
                        self.functions.insert(func.name.clone(), func.clone());
                        found = true;
                        break;
                    }
                }
                
                if !found {
                    for struct_def in &structs {
                        if &struct_def.name == item_name {
                            if !struct_def.is_exported {
                                return Err(format!("Struct '{}' is not exported from module '{}'", 
                                    item_name, import.path.join(".")));
                            }
                            self.structs.insert(struct_def.name.clone(), struct_def.clone());
                            found = true;
                            break;
                        }
                    }
                }
                
                if !found {
                    for global in &globals {
                        if &global.name == item_name {
                            if !global.is_exported {
                                return Err(format!("Variable '{}' is not exported from module '{}'", 
                                    item_name, import.path.join(".")));
                            }
                            let value = self.evaluate_expression(&global.value)?;
                            self.environment.define(global.name.clone(), value);
                            found = true;
                            break;
                        }
                    }
                }
                
                if !found {
                    return Err(format!("Symbol '{}' not found in module '{}'", 
                        item_name, import.path.join(".")));
                }
            }
        }
        
        Ok(())
    }
    
    fn initialize_global(&mut self, global: &GlobalVariable) -> Result<(), String> {
        let value = self.evaluate_expression(&global.value)?;
        self.environment.define(global.name.clone(), value);
        Ok(())
    }
    
    fn execute_statement(&mut self, statement: &Statement) -> Result<ControlFlow, String> {
        match statement {
            Statement::Return(expr) => {
                let value = self.evaluate_expression(expr)?;
                Ok(ControlFlow::Return(value))
            }
            Statement::VariableDeclaration { name, var_type, value } => {
                let value = self.evaluate_expression(value)?;
                
                if let Some(_expected_type) = var_type {
                }
                
                self.environment.define(name.clone(), value);
                Ok(ControlFlow::None)
            }
            Statement::Assignment { name, value } => {
                let value = self.evaluate_expression(value)?;
                self.environment.set(name, value)?;
                Ok(ControlFlow::None)
            }
            Statement::MemberAssignment { object, member, value } => {
                let new_value = self.evaluate_expression(value)?;
                
                if matches!(object, Expression::This) {
                    if let Some(ref mut instance) = self.current_struct_instance {
                        instance.insert(member.clone(), new_value);
                        return Ok(ControlFlow::None);
                    } else {
                        return Err("'this' can only be used within struct methods".to_string());
                    }
                }
                
                Err("Member assignment to non-this objects not yet supported".to_string())
            }
            Statement::ArrayAssignment { array, index, value } => {
                let new_value = self.evaluate_expression(value)?;
                
                let index_value = self.evaluate_expression(index)?;
                let index_num = match index_value {
                    Value::Int32(i) => i as usize,
                    Value::Int64(i) => i as usize,
                    Value::Uint32(i) => i as usize,
                    Value::Uint64(i) => i as usize,
                    _ => return Err(format!("Array index must be an integer, got {:?}", index_value)),
                };
                
                if let Expression::Identifier(array_name) = array {
                    let array_value = self.environment.get(array_name)
                        .ok_or_else(|| format!("Undefined variable: {}", array_name))?;

                    if let Value::Array(ref elements) = array_value {
                        let mut borrowed = elements.borrow_mut();
                        if index_num >= borrowed.len() {
                            return Err(format!("Array index out of bounds: {} >= {}", index_num, borrowed.len()));
                        }
                        borrowed[index_num] = new_value;
                        Ok(ControlFlow::None)
                    } else {
                        Err(format!("Cannot index into non-array value"))
                    }
                } else if let Expression::MemberAccess { object, member } = array {
                    if let Expression::Identifier(object_name) = &**object {
                        let object_value = self.environment.get(object_name)
                            .ok_or_else(|| format!("Undefined variable: {}", object_name))?;
                        
                        if let Value::StructInstance { ref fields, .. } = object_value {
                            if let Some(Value::Array(elements)) = fields.get(member) {
                                let mut borrowed = elements.borrow_mut();
                                if index_num >= borrowed.len() {
                                    return Err(format!("Array index out of bounds: {} >= {}", index_num, borrowed.len()));
                                }
                                borrowed[index_num] = new_value;
                                Ok(ControlFlow::None)
                            } else {
                                Err(format!("Member '{}' is not an array", member))
                            }
                        } else {
                            Err(format!("Cannot access member '{}' on non-struct value", member))
                        }
                    } else {
                        Err("Array assignment only supported for simple member access (object.member[index])".to_string())
                    }
                } else {
                    Err("Array assignment only supported for array variables or struct members".to_string())
                }
            }
            Statement::CompoundAssignment { target, operator, value } => {
                
                let current_value = self.environment.get(target)
                    .ok_or_else(|| format!("Undefined variable: {}", target))?;
                
                let rhs_value = self.evaluate_expression(value)?;
                
                let new_value = match operator {
                    CompoundOperator::AddAssign => {
                        self.evaluate_binary_op(&current_value, &BinaryOperator::Add, &rhs_value)?
                    }
                    CompoundOperator::SubAssign => {
                        self.evaluate_binary_op(&current_value, &BinaryOperator::Subtract, &rhs_value)?
                    }
                    CompoundOperator::MulAssign => {
                        self.evaluate_binary_op(&current_value, &BinaryOperator::Multiply, &rhs_value)?
                    }
                    CompoundOperator::DivAssign => {
                        self.evaluate_binary_op(&current_value, &BinaryOperator::Divide, &rhs_value)?
                    }
                    CompoundOperator::ModAssign => {
                        self.evaluate_binary_op(&current_value, &BinaryOperator::Modulo, &rhs_value)?
                    }
                };
                
                self.environment.set(target, new_value)?;
                Ok(ControlFlow::None)
            }
            Statement::Increment { target } => {
                let current_value = self.evaluate_expression(target)?;
                
                let one = match current_value {
                    Value::Int8(_) => Value::Int8(1),
                    Value::Int16(_) => Value::Int16(1),
                    Value::Int32(_) => Value::Int32(1),
                    Value::Int64(_) => Value::Int64(1),
                    Value::Int128(_) => Value::Int128(1),
                    Value::Uint8(_) => Value::Uint8(1),
                    Value::Uint16(_) => Value::Uint16(1),
                    Value::Uint32(_) => Value::Uint32(1),
                    Value::Uint64(_) => Value::Uint64(1),
                    Value::Uint128(_) => Value::Uint128(1),
                    Value::Float32(_) => Value::Float32(1.0),
                    Value::Float64(_) => Value::Float64(1.0),
                    _ => return Err(format!("Cannot increment non-numeric value")),
                };
                
                let new_value = self.evaluate_binary_op(&current_value, &BinaryOperator::Add, &one)?;
                
                match target {
                    Expression::Identifier(name) => {
                        self.environment.set(name, new_value)?;
                    }
                    Expression::MemberAccess { object, member } => {
                        if matches!(**object, Expression::This) {
                            if let Some(ref mut instance) = self.current_struct_instance {
                                instance.insert(member.clone(), new_value);
                            } else {
                                return Err("'this' can only be used within struct methods".to_string());
                            }
                        } else {
                            return Err("Increment only supported for variables, 'this' members, or static members".to_string());
                        }
                    }
                    _ => return Err("Increment only supported for variables and member access".to_string()),
                }
                Ok(ControlFlow::None)
            }
            Statement::Decrement { target } => {
                let current_value = self.evaluate_expression(target)?;
                
                let one = match current_value {
                    Value::Int8(_) => Value::Int8(1),
                    Value::Int16(_) => Value::Int16(1),
                    Value::Int32(_) => Value::Int32(1),
                    Value::Int64(_) => Value::Int64(1),
                    Value::Int128(_) => Value::Int128(1),
                    Value::Uint8(_) => Value::Uint8(1),
                    Value::Uint16(_) => Value::Uint16(1),
                    Value::Uint32(_) => Value::Uint32(1),
                    Value::Uint64(_) => Value::Uint64(1),
                    Value::Uint128(_) => Value::Uint128(1),
                    Value::Float32(_) => Value::Float32(1.0),
                    Value::Float64(_) => Value::Float64(1.0),
                    _ => return Err(format!("Cannot decrement non-numeric value")),
                };
                
                let new_value = self.evaluate_binary_op(&current_value, &BinaryOperator::Subtract, &one)?;
                
                match target {
                    Expression::Identifier(name) => {
                        self.environment.set(name, new_value)?;
                    }
                    Expression::MemberAccess { object, member } => {
                        if matches!(**object, Expression::This) {
                            if let Some(ref mut instance) = self.current_struct_instance {
                                instance.insert(member.clone(), new_value);
                            } else {
                                return Err("'this' can only be used within struct methods".to_string());
                            }
                        } else {
                            return Err("Decrement only supported for variables, 'this' members, or static members".to_string());
                        }
                    }
                    _ => return Err("Decrement only supported for variables and member access".to_string()),
                }
                Ok(ControlFlow::None)
            }
            Statement::If { condition, then_block, elif_branches, else_block } => {
                let condition_value = self.evaluate_expression(condition)?;
                
                if condition_value.is_truthy() {
                    for stmt in then_block {
                        let flow = self.execute_statement(stmt)?;
                        if !matches!(flow, ControlFlow::None) {
                            return Ok(flow);
                        }
                    }
                } else {
                    let mut executed = false;
                    for (elif_condition, elif_block) in elif_branches {
                        let elif_value = self.evaluate_expression(elif_condition)?;
                        if elif_value.is_truthy() {
                            for stmt in elif_block {
                                let flow = self.execute_statement(stmt)?;
                                if !matches!(flow, ControlFlow::None) {
                                    return Ok(flow);
                                }
                            }
                            executed = true;
                            break;
                        }
                    }
                    
                    if !executed {
                        if let Some(else_statements) = else_block {
                            for stmt in else_statements {
                                let flow = self.execute_statement(stmt)?;
                                if !matches!(flow, ControlFlow::None) {
                                    return Ok(flow);
                                }
                            }
                        }
                    }
                }
                
                Ok(ControlFlow::None)
            }
            Statement::While { condition, body } => {
                loop {
                    let condition_value = self.evaluate_expression(condition)?;
                    if !condition_value.is_truthy() {
                        break;
                    }
                    
                    for stmt in body {
                        let flow = self.execute_statement(stmt)?;
                        match flow {
                            ControlFlow::None => {}
                            ControlFlow::Break => return Ok(ControlFlow::None),
                            ControlFlow::Continue => break,
                            ControlFlow::Return(v) => return Ok(ControlFlow::Return(v)),
                        }
                    }
                }
                Ok(ControlFlow::None)
            }
            Statement::For { init, condition, increment, body } => {
                self.environment.push_scope();
                
                self.execute_statement(init)?;
                
                loop {
                    let condition_value = self.evaluate_expression(condition)?;
                    if !condition_value.is_truthy() {
                        break;
                    }
                    
                    for stmt in body {
                        let flow = self.execute_statement(stmt)?;
                        match flow {
                            ControlFlow::None => {}
                            ControlFlow::Break => {
                                self.environment.pop_scope();
                                return Ok(ControlFlow::None);
                            }
                            ControlFlow::Continue => break,
                            ControlFlow::Return(v) => {
                                self.environment.pop_scope();
                                return Ok(ControlFlow::Return(v));
                            }
                        }
                    }
                    
                    self.execute_statement(increment)?;
                }
                
                self.environment.pop_scope();
                Ok(ControlFlow::None)
            }
            Statement::ForIn { variable, var_type: _, iterable, body } => {
                self.environment.push_scope();
                
                let array_value = self.evaluate_expression(iterable)?;
                
                let elements = match array_value {
                    Value::Array(arr_ref) => {
                        arr_ref.borrow().clone()
                    },
                    Value::StructInstance { ref struct_name, ref fields } if struct_name == "Util::ArrayList" || struct_name.starts_with("Util::ArrayList<") => {
                        match fields.get("_data") {
                            Some(Value::Array(arr_ref)) => arr_ref.borrow().clone(),
                            _ => return Err("ArrayList missing or corrupted _data field".to_string()),
                        }
                    },
                    _ => return Err(format!("For-in loop requires an array or ArrayList, found {:?}", array_value)),
                };
                
                for element in elements.iter() {
                    self.environment.define(variable.clone(), element.clone());
                    
                    for stmt in body {
                        let flow = self.execute_statement(stmt)?;
                        match flow {
                            ControlFlow::None => {}
                            ControlFlow::Break => {
                                self.environment.pop_scope();
                                return Ok(ControlFlow::None);
                            }
                            ControlFlow::Continue => break,
                            ControlFlow::Return(v) => {
                                self.environment.pop_scope();
                                return Ok(ControlFlow::Return(v));
                            }
                        }
                    }
                }
                
                self.environment.pop_scope();
                Ok(ControlFlow::None)
            }
            Statement::DoWhile { body, condition } => {
                loop {
                    for stmt in body {
                        let flow = self.execute_statement(stmt)?;
                        match flow {
                            ControlFlow::None => {}
                            ControlFlow::Break => return Ok(ControlFlow::None),
                            ControlFlow::Continue => break,
                            ControlFlow::Return(v) => return Ok(ControlFlow::Return(v)),
                        }
                    }
                    
                    let condition_value = self.evaluate_expression(condition)?;
                    if !condition_value.is_truthy() {
                        break;
                    }
                }
                Ok(ControlFlow::None)
            }
            Statement::Loop { body } => {
                loop {
                    for stmt in body {
                        let flow = self.execute_statement(stmt)?;
                        match flow {
                            ControlFlow::None => {}
                            ControlFlow::Break => return Ok(ControlFlow::None),
                            ControlFlow::Continue => break,
                            ControlFlow::Return(v) => return Ok(ControlFlow::Return(v)),
                        }
                    }
                }
            }
            Statement::Break => Ok(ControlFlow::Break),
            Statement::Continue => Ok(ControlFlow::Continue),
            Statement::Expression(expr) => {
                self.evaluate_expression(expr)?;
                Ok(ControlFlow::None)
            }
        }
    }
    
    fn evaluate_expression(&mut self, expr: &Expression) -> Result<Value, String> {
        match expr {
            Expression::IntLiteral(n) => Ok(Value::Int32(*n as i32)),
            Expression::FloatLiteral(f) => Ok(Value::Float64(*f)),
            Expression::CharLiteral(c) => Ok(Value::Char(*c)),
            Expression::StringLiteral(s) => Ok(Value::String(s.clone())),
            Expression::BoolLiteral(b) => Ok(Value::Bool(*b)),
            Expression::Identifier(name) => {
                self.environment.get(name)
                    .ok_or_else(|| format!("Undefined variable: {}", name))
            }
            Expression::ArrayLiteral(elements) => {
                let mut values = Vec::new();
                for elem in elements {
                    values.push(self.evaluate_expression(elem)?);
                }
                Ok(Value::Array(Rc::new(RefCell::new(values))))
            }
            Expression::ArrayAllocation(size_expr) => {
                let size_value = self.evaluate_expression(size_expr)?;
                let size = match size_value {
                    Value::Int32(n) if n >= 0 => n as usize,
                    Value::Int8(n) if n >= 0 => n as usize,
                    Value::Int16(n) if n >= 0 => n as usize,
                    Value::Int64(n) if n >= 0 => n as usize,
                    Value::Uint8(n) => n as usize,
                    Value::Uint16(n) => n as usize,
                    Value::Uint32(n) => n as usize,
                    Value::Uint64(n) => n as usize,
                    _ => return Err(format!("Array size must be a non-negative integer, got {:?}", size_value)),
                };
                let default_value = Value::Int32(0);
                Ok(Value::Array(Rc::new(RefCell::new(vec![default_value; size]))))
            }
            Expression::ArrayIndex { array, index } => {
                let array_value = self.evaluate_expression(array)?;
                let index_value = self.evaluate_expression(index)?;
                
                match array_value {
                    Value::Array(ref elements) => {
                        let borrowed = elements.borrow();
                        
                        let raw_idx = match index_value {
                            Value::Int32(n) => n as i64,
                            Value::Int8(n) => n as i64,
                            Value::Int16(n) => n as i64,
                            Value::Int64(n) => n,
                            Value::Int128(n) => n as i64,
                            Value::Uint8(n) => n as i64,
                            Value::Uint16(n) => n as i64,
                            Value::Uint32(n) => n as i64,
                            Value::Uint64(n) => n as i64,
                            Value::Uint128(n) => n as i64,
                            _ => return Err(format!("Array index must be an integer, got {:?}", index_value)),
                        };
                        
                        let len = borrowed.len() as i64;
                        let idx = if raw_idx < 0 {
                            let positive_idx = len + raw_idx;
                            if positive_idx < 0 {
                                return Err(format!("Array index out of bounds: {} (length is {})", raw_idx, len));
                            }
                            positive_idx as usize
                        } else {
                            raw_idx as usize
                        };
                        
                        if idx >= borrowed.len() {
                            return Err(format!("Array index out of bounds: {} (length is {})", raw_idx, borrowed.len()));
                        }
                        
                        Ok(borrowed[idx].clone())
                    }
                    Value::String(ref s) => {
                        let raw_idx = match index_value {
                            Value::Int32(n) => n as i64,
                            Value::Int8(n) => n as i64,
                            Value::Int16(n) => n as i64,
                            Value::Int64(n) => n,
                            Value::Int128(n) => n as i64,
                            Value::Uint8(n) => n as i64,
                            Value::Uint16(n) => n as i64,
                            Value::Uint32(n) => n as i64,
                            Value::Uint64(n) => n as i64,
                            Value::Uint128(n) => n as i64,
                            _ => return Err(format!("String index must be an integer, got {:?}", index_value)),
                        };
                        
                        let len = s.len() as i64;
                        let idx = if raw_idx < 0 {
                            let positive_idx = len + raw_idx;
                            if positive_idx < 0 {
                                return Err(format!("String index out of bounds: {} (length is {})", raw_idx, len));
                            }
                            positive_idx as usize
                        } else {
                            raw_idx as usize
                        };
                        
                        if idx >= s.len() {
                            return Err(format!("String index out of bounds: {} (length is {})", raw_idx, s.len()));
                        }
                        
                        let ch = s.chars().nth(idx).unwrap();
                        Ok(Value::Char(ch))
                    }
                    _ => Err(format!("Cannot index non-array type: {:?}", array_value)),
                }
            }
            Expression::FunctionCall { name, arguments } => {
                match name.as_str() {
                    "len" if arguments.len() == 1 => {
                        let arg = self.evaluate_expression(&arguments[0])?;
                        match arg {
                            Value::Array(ref arr) => Ok(Value::Int32(arr.borrow().len() as i32)),
                            Value::String(ref s) => Ok(Value::Int32(s.len() as i32)),
                            _ => Err("len() requires array or string".to_string())
                        }
                    }
                    "type" if arguments.len() == 1 => {
                        let arg = self.evaluate_expression(&arguments[0])?;
                        let type_name = match arg {
                            Value::Int8(_) => "int8",
                            Value::Int16(_) => "int16",
                            Value::Int32(_) => "int32",
                            Value::Int64(_) => "int64",
                            Value::Int128(_) => "int128",
                            Value::Uint8(_) => "uint8",
                            Value::Uint16(_) => "uint16",
                            Value::Uint32(_) => "uint32",
                            Value::Uint64(_) => "uint64",
                            Value::Uint128(_) => "uint128",
                            Value::Float32(_) => "float32",
                            Value::Float64(_) => "float64",
                            Value::Char(_) => "char",
                            Value::String(_) => "string",
                            Value::Bool(_) => "bool",
                            Value::Array(_) => "array",
                            Value::StructInstance { ref struct_name, .. } => struct_name,
                            Value::NativeHandle { ref struct_name, .. } => struct_name,
                            Value::Void => "void",
                        };
                        Ok(Value::String(type_name.to_string()))
                    }
                    _ => self.call_function(name, arguments)
                }
            }
            Expression::MethodCall { object, method, arguments } => {
                let object_value = self.evaluate_expression(object)?;
                
                if let Value::StructInstance { ref struct_name, ref fields } = object_value {
                    return self.call_struct_method(struct_name, fields, method, arguments);
                }
                
                if let Value::NativeHandle { ref struct_name, handle_id } = object_value {
                    return self.call_native_method(struct_name, handle_id, method, arguments);
                }
                
                let mut method_args = vec![object_value];
                for arg in arguments {
                    method_args.push(self.evaluate_expression(arg)?);
                }
                
                self.call_function_with_values(method, method_args)
            }
            Expression::TypeCast { target_type, value } => {
                let value = self.evaluate_expression(value)?;
                self.cast_value(&value, target_type)
            }
            Expression::FormattedString(parts) => {
                let mut result = String::new();
                for part in parts {
                    match part {
                        FormatPart::Literal(s) => result.push_str(s),
                        FormatPart::Expression(expr) => {
                            let value = self.evaluate_expression(expr)?;
                            result.push_str(&value.to_string());
                        }
                    }
                }
                Ok(Value::String(result))
            }
            Expression::Binary { left, operator, right } => {
                let left_val = self.evaluate_expression(left)?;
                let right_val = self.evaluate_expression(right)?;
                self.evaluate_binary_op(&left_val, operator, &right_val)
            }
            Expression::Unary { operator, operand } => {
                let operand_val = self.evaluate_expression(operand)?;
                self.evaluate_unary_op(operator, &operand_val)
            }
            Expression::This => {
                Err("'this' must be used with member access (e.g., this.x)".to_string())
            }
            Expression::MemberAccess { object, member } => { 
                if matches!(**object, Expression::This) {
                    if let Some(ref struct_name) = self.current_struct_name {
                        if let Some(ref fields) = self.current_struct_instance {
                            return fields.get(member)
                                .cloned()
                                .ok_or_else(|| format!("Field '{}' not found in current struct instance", member));
                        } else {
                            return Err("'this' can only be used within struct methods".to_string());
                        }
                    } else {
                        return Err("'this' can only be used within struct methods".to_string());
                    }
                }
                
                let object_value = self.evaluate_expression(object)?;
                
                match object_value {
                    Value::StructInstance { ref struct_name, ref fields } => {        
                        fields.get(member)
                            .cloned()
                            .ok_or_else(|| format!("Struct '{}' has no field '{}'", struct_name, member))
                    }
                    _ => Err(format!("Cannot access member '{}' on non-struct value {:?}", member, object_value))
                }
            }
        }
    }
    
    fn to_f64(&self, value: &Value) -> Option<f64> {
        match value {
            Value::Int8(n) => Some(*n as f64),
            Value::Int16(n) => Some(*n as f64),
            Value::Int32(n) => Some(*n as f64),
            Value::Int64(n) => Some(*n as f64),
            Value::Int128(n) => Some(*n as f64),
            Value::Uint8(n) => Some(*n as f64),
            Value::Uint16(n) => Some(*n as f64),
            Value::Uint32(n) => Some(*n as f64),
            Value::Uint64(n) => Some(*n as f64),
            Value::Uint128(n) => Some(*n as f64),
            Value::Float32(n) => Some(*n as f64),
            Value::Float64(n) => Some(*n),
            _ => None,
        }
    }
    
    fn to_f32(&self, value: &Value) -> Option<f32> {
        match value {
            Value::Int8(n) => Some(*n as f32),
            Value::Int16(n) => Some(*n as f32),
            Value::Int32(n) => Some(*n as f32),
            Value::Int64(n) => Some(*n as f32),
            Value::Int128(n) => Some(*n as f32),
            Value::Uint8(n) => Some(*n as f32),
            Value::Uint16(n) => Some(*n as f32),
            Value::Uint32(n) => Some(*n as f32),
            Value::Uint64(n) => Some(*n as f32),
            Value::Uint128(n) => Some(*n as f32),
            Value::Float32(n) => Some(*n),
            Value::Float64(n) => Some(*n as f32),
            _ => None,
        }
    }
    
    fn to_i64(&self, value: &Value) -> Option<i64> {
        match value {
            Value::Int8(n) => Some(*n as i64),
            Value::Int16(n) => Some(*n as i64),
            Value::Int32(n) => Some(*n as i64),
            Value::Int64(n) => Some(*n),
            Value::Int128(n) => Some(*n as i64),
            Value::Uint8(n) => Some(*n as i64),
            Value::Uint16(n) => Some(*n as i64),
            Value::Uint32(n) => Some(*n as i64),
            Value::Uint64(n) => Some(*n as i64),
            Value::Uint128(n) => Some(*n as i64),
            _ => None,
        }
    }
    
    fn is_numeric(&self, value: &Value) -> bool {
        matches!(
            value,
            Value::Int8(_) | Value::Int16(_) | Value::Int32(_) | Value::Int64(_) | Value::Int128(_) |
            Value::Uint8(_) | Value::Uint16(_) | Value::Uint32(_) | Value::Uint64(_) | Value::Uint128(_) |
            Value::Float32(_) | Value::Float64(_)
        )
    }
    
    fn is_float(&self, value: &Value) -> bool {
        matches!(value, Value::Float32(_) | Value::Float64(_))
    }
    
    fn cast_value(&mut self, value: &Value, target_type: &Type) -> Result<Value, String> {        
        match target_type {
            Type::Int8 => self.cast_to_int8(value),
            Type::Int16 => self.cast_to_int16(value),
            Type::Int32 => self.cast_to_int32(value),
            Type::Int64 => self.cast_to_int64(value),
            Type::Int128 => self.cast_to_int128(value),
            Type::Uint8 => self.cast_to_uint8(value),
            Type::Uint16 => self.cast_to_uint16(value),
            Type::Uint32 => self.cast_to_uint32(value),
            Type::Uint64 => self.cast_to_uint64(value),
            Type::Uint128 => self.cast_to_uint128(value),
            Type::Float32 => self.cast_to_float32(value),
            Type::Float64 => self.cast_to_float64(value),
            Type::Char => self.cast_to_char(value),
            Type::String => self.cast_to_string(value),
            Type::Bool => self.cast_to_bool(value),
            Type::Array(_) => Err("Cannot cast to array type".to_string()),
            Type::Custom(type_name) => {
                if let Value::StructInstance { struct_name, .. } = value {
                    if struct_name == type_name {
                        Ok(value.clone())
                    } else {
                        Err(format!("Cannot cast struct '{}' to '{}'", struct_name, type_name))
                    }
                } else {
                    Err(format!("Type conversion to '{}' not yet implemented", type_name))
                }
            }
            Type::Void => Err("Cannot cast to void type".to_string()),
        }
    }
    
    fn cast_to_int8(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Int8(*n)),
            Value::Int16(n) => Ok(Value::Int8(*n as i8)),
            Value::Int32(n) => Ok(Value::Int8(*n as i8)),
            Value::Int64(n) => Ok(Value::Int8(*n as i8)),
            Value::Int128(n) => Ok(Value::Int8(*n as i8)),
            Value::Uint8(n) => Ok(Value::Int8(*n as i8)),
            Value::Uint16(n) => Ok(Value::Int8(*n as i8)),
            Value::Uint32(n) => Ok(Value::Int8(*n as i8)),
            Value::Uint64(n) => Ok(Value::Int8(*n as i8)),
            Value::Uint128(n) => Ok(Value::Int8(*n as i8)),
            Value::Float32(n) => Ok(Value::Int8(*n as i8)),
            Value::Float64(n) => Ok(Value::Int8(*n as i8)),
            Value::Bool(b) => Ok(Value::Int8(if *b { 1 } else { 0 })),
            Value::String(s) => s.parse::<i8>()
                .map(Value::Int8)
                .map_err(|_| format!("Cannot convert string '{}' to int8", s)),
            _ => Err(format!("Cannot convert {:?} to int8", value)),
        }
    }
    
    fn cast_to_int16(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Int16(*n as i16)),
            Value::Int16(n) => Ok(Value::Int16(*n)),
            Value::Int32(n) => Ok(Value::Int16(*n as i16)),
            Value::Int64(n) => Ok(Value::Int16(*n as i16)),
            Value::Int128(n) => Ok(Value::Int16(*n as i16)),
            Value::Uint8(n) => Ok(Value::Int16(*n as i16)),
            Value::Uint16(n) => Ok(Value::Int16(*n as i16)),
            Value::Uint32(n) => Ok(Value::Int16(*n as i16)),
            Value::Uint64(n) => Ok(Value::Int16(*n as i16)),
            Value::Uint128(n) => Ok(Value::Int16(*n as i16)),
            Value::Float32(n) => Ok(Value::Int16(*n as i16)),
            Value::Float64(n) => Ok(Value::Int16(*n as i16)),
            Value::Bool(b) => Ok(Value::Int16(if *b { 1 } else { 0 })),
            Value::String(s) => s.parse::<i16>()
                .map(Value::Int16)
                .map_err(|_| format!("Cannot convert string '{}' to int16", s)),
            _ => Err(format!("Cannot convert {:?} to int16", value)),
        }
    }
    
    fn cast_to_int32(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Int32(*n as i32)),
            Value::Int16(n) => Ok(Value::Int32(*n as i32)),
            Value::Int32(n) => Ok(Value::Int32(*n)),
            Value::Int64(n) => Ok(Value::Int32(*n as i32)),
            Value::Int128(n) => Ok(Value::Int32(*n as i32)),
            Value::Uint8(n) => Ok(Value::Int32(*n as i32)),
            Value::Uint16(n) => Ok(Value::Int32(*n as i32)),
            Value::Uint32(n) => Ok(Value::Int32(*n as i32)),
            Value::Uint64(n) => Ok(Value::Int32(*n as i32)),
            Value::Uint128(n) => Ok(Value::Int32(*n as i32)),
            Value::Float32(n) => Ok(Value::Int32(*n as i32)),
            Value::Float64(n) => Ok(Value::Int32(*n as i32)),
            Value::Bool(b) => Ok(Value::Int32(if *b { 1 } else { 0 })),
            Value::Char(c) => Ok(Value::Int32(*c as i32)),
            Value::String(s) => s.parse::<i32>()
                .map(Value::Int32)
                .map_err(|_| format!("Cannot convert string '{}' to int32", s)),
            _ => Err(format!("Cannot convert {:?} to int32", value)),
        }
    }
    
    fn cast_to_int64(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Int64(*n as i64)),
            Value::Int16(n) => Ok(Value::Int64(*n as i64)),
            Value::Int32(n) => Ok(Value::Int64(*n as i64)),
            Value::Int64(n) => Ok(Value::Int64(*n)),
            Value::Int128(n) => Ok(Value::Int64(*n as i64)),
            Value::Uint8(n) => Ok(Value::Int64(*n as i64)),
            Value::Uint16(n) => Ok(Value::Int64(*n as i64)),
            Value::Uint32(n) => Ok(Value::Int64(*n as i64)),
            Value::Uint64(n) => Ok(Value::Int64(*n as i64)),
            Value::Uint128(n) => Ok(Value::Int64(*n as i64)),
            Value::Float32(n) => Ok(Value::Int64(*n as i64)),
            Value::Float64(n) => Ok(Value::Int64(*n as i64)),
            Value::Bool(b) => Ok(Value::Int64(if *b { 1 } else { 0 })),
            Value::Char(c) => Ok(Value::Int64(*c as i64)),
            Value::String(s) => s.parse::<i64>()
                .map(Value::Int64)
                .map_err(|_| format!("Cannot convert string '{}' to int64", s)),
            _ => Err(format!("Cannot convert {:?} to int64", value)),
        }
    }
    
    fn cast_to_int128(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Int128(*n as i128)),
            Value::Int16(n) => Ok(Value::Int128(*n as i128)),
            Value::Int32(n) => Ok(Value::Int128(*n as i128)),
            Value::Int64(n) => Ok(Value::Int128(*n as i128)),
            Value::Int128(n) => Ok(Value::Int128(*n)),
            Value::Uint8(n) => Ok(Value::Int128(*n as i128)),
            Value::Uint16(n) => Ok(Value::Int128(*n as i128)),
            Value::Uint32(n) => Ok(Value::Int128(*n as i128)),
            Value::Uint64(n) => Ok(Value::Int128(*n as i128)),
            Value::Uint128(n) => Ok(Value::Int128(*n as i128)),
            Value::Float32(n) => Ok(Value::Int128(*n as i128)),
            Value::Float64(n) => Ok(Value::Int128(*n as i128)),
            Value::Bool(b) => Ok(Value::Int128(if *b { 1 } else { 0 })),
            Value::Char(c) => Ok(Value::Int128(*c as i128)),
            Value::String(s) => s.parse::<i128>()
                .map(Value::Int128)
                .map_err(|_| format!("Cannot convert string '{}' to int128", s)),
            _ => Err(format!("Cannot convert {:?} to int128", value)),
        }
    }
    
    fn cast_to_uint8(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Uint8(*n as u8)),
            Value::Int16(n) => Ok(Value::Uint8(*n as u8)),
            Value::Int32(n) => Ok(Value::Uint8(*n as u8)),
            Value::Int64(n) => Ok(Value::Uint8(*n as u8)),
            Value::Int128(n) => Ok(Value::Uint8(*n as u8)),
            Value::Uint8(n) => Ok(Value::Uint8(*n)),
            Value::Uint16(n) => Ok(Value::Uint8(*n as u8)),
            Value::Uint32(n) => Ok(Value::Uint8(*n as u8)),
            Value::Uint64(n) => Ok(Value::Uint8(*n as u8)),
            Value::Uint128(n) => Ok(Value::Uint8(*n as u8)),
            Value::Float32(n) => Ok(Value::Uint8(*n as u8)),
            Value::Float64(n) => Ok(Value::Uint8(*n as u8)),
            Value::Bool(b) => Ok(Value::Uint8(if *b { 1 } else { 0 })),
            Value::String(s) => s.parse::<u8>()
                .map(Value::Uint8)
                .map_err(|_| format!("Cannot convert string '{}' to uint8", s)),
            _ => Err(format!("Cannot convert {:?} to uint8", value)),
        }
    }
    
    fn cast_to_uint16(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Uint16(*n as u16)),
            Value::Int16(n) => Ok(Value::Uint16(*n as u16)),
            Value::Int32(n) => Ok(Value::Uint16(*n as u16)),
            Value::Int64(n) => Ok(Value::Uint16(*n as u16)),
            Value::Int128(n) => Ok(Value::Uint16(*n as u16)),
            Value::Uint8(n) => Ok(Value::Uint16(*n as u16)),
            Value::Uint16(n) => Ok(Value::Uint16(*n)),
            Value::Uint32(n) => Ok(Value::Uint16(*n as u16)),
            Value::Uint64(n) => Ok(Value::Uint16(*n as u16)),
            Value::Uint128(n) => Ok(Value::Uint16(*n as u16)),
            Value::Float32(n) => Ok(Value::Uint16(*n as u16)),
            Value::Float64(n) => Ok(Value::Uint16(*n as u16)),
            Value::Bool(b) => Ok(Value::Uint16(if *b { 1 } else { 0 })),
            Value::String(s) => s.parse::<u16>()
                .map(Value::Uint16)
                .map_err(|_| format!("Cannot convert string '{}' to uint16", s)),
            _ => Err(format!("Cannot convert {:?} to uint16", value)),
        }
    }
    
    fn cast_to_uint32(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Uint32(*n as u32)),
            Value::Int16(n) => Ok(Value::Uint32(*n as u32)),
            Value::Int32(n) => Ok(Value::Uint32(*n as u32)),
            Value::Int64(n) => Ok(Value::Uint32(*n as u32)),
            Value::Int128(n) => Ok(Value::Uint32(*n as u32)),
            Value::Uint8(n) => Ok(Value::Uint32(*n as u32)),
            Value::Uint16(n) => Ok(Value::Uint32(*n as u32)),
            Value::Uint32(n) => Ok(Value::Uint32(*n)),
            Value::Uint64(n) => Ok(Value::Uint32(*n as u32)),
            Value::Uint128(n) => Ok(Value::Uint32(*n as u32)),
            Value::Float32(n) => Ok(Value::Uint32(*n as u32)),
            Value::Float64(n) => Ok(Value::Uint32(*n as u32)),
            Value::Bool(b) => Ok(Value::Uint32(if *b { 1 } else { 0 })),
            Value::Char(c) => Ok(Value::Uint32(*c as u32)),
            Value::String(s) => s.parse::<u32>()
                .map(Value::Uint32)
                .map_err(|_| format!("Cannot convert string '{}' to uint32", s)),
            _ => Err(format!("Cannot convert {:?} to uint32", value)),
        }
    }
    
    fn cast_to_uint64(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Uint64(*n as u64)),
            Value::Int16(n) => Ok(Value::Uint64(*n as u64)),
            Value::Int32(n) => Ok(Value::Uint64(*n as u64)),
            Value::Int64(n) => Ok(Value::Uint64(*n as u64)),
            Value::Int128(n) => Ok(Value::Uint64(*n as u64)),
            Value::Uint8(n) => Ok(Value::Uint64(*n as u64)),
            Value::Uint16(n) => Ok(Value::Uint64(*n as u64)),
            Value::Uint32(n) => Ok(Value::Uint64(*n as u64)),
            Value::Uint64(n) => Ok(Value::Uint64(*n)),
            Value::Uint128(n) => Ok(Value::Uint64(*n as u64)),
            Value::Float32(n) => Ok(Value::Uint64(*n as u64)),
            Value::Float64(n) => Ok(Value::Uint64(*n as u64)),
            Value::Bool(b) => Ok(Value::Uint64(if *b { 1 } else { 0 })),
            Value::Char(c) => Ok(Value::Uint64(*c as u64)),
            Value::String(s) => s.parse::<u64>()
                .map(Value::Uint64)
                .map_err(|_| format!("Cannot convert string '{}' to uint64", s)),
            _ => Err(format!("Cannot convert {:?} to uint64", value)),
        }
    }
    
    fn cast_to_uint128(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Uint128(*n as u128)),
            Value::Int16(n) => Ok(Value::Uint128(*n as u128)),
            Value::Int32(n) => Ok(Value::Uint128(*n as u128)),
            Value::Int64(n) => Ok(Value::Uint128(*n as u128)),
            Value::Int128(n) => Ok(Value::Uint128(*n as u128)),
            Value::Uint8(n) => Ok(Value::Uint128(*n as u128)),
            Value::Uint16(n) => Ok(Value::Uint128(*n as u128)),
            Value::Uint32(n) => Ok(Value::Uint128(*n as u128)),
            Value::Uint64(n) => Ok(Value::Uint128(*n as u128)),
            Value::Uint128(n) => Ok(Value::Uint128(*n)),
            Value::Float32(n) => Ok(Value::Uint128(*n as u128)),
            Value::Float64(n) => Ok(Value::Uint128(*n as u128)),
            Value::Bool(b) => Ok(Value::Uint128(if *b { 1 } else { 0 })),
            Value::Char(c) => Ok(Value::Uint128(*c as u128)),
            Value::String(s) => s.parse::<u128>()
                .map(Value::Uint128)
                .map_err(|_| format!("Cannot convert string '{}' to uint128", s)),
            _ => Err(format!("Cannot convert {:?} to uint128", value)),
        }
    }
    
    fn cast_to_float32(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Float32(*n as f32)),
            Value::Int16(n) => Ok(Value::Float32(*n as f32)),
            Value::Int32(n) => Ok(Value::Float32(*n as f32)),
            Value::Int64(n) => Ok(Value::Float32(*n as f32)),
            Value::Int128(n) => Ok(Value::Float32(*n as f32)),
            Value::Uint8(n) => Ok(Value::Float32(*n as f32)),
            Value::Uint16(n) => Ok(Value::Float32(*n as f32)),
            Value::Uint32(n) => Ok(Value::Float32(*n as f32)),
            Value::Uint64(n) => Ok(Value::Float32(*n as f32)),
            Value::Uint128(n) => Ok(Value::Float32(*n as f32)),
            Value::Float32(n) => Ok(Value::Float32(*n)),
            Value::Float64(n) => Ok(Value::Float32(*n as f32)),
            Value::Bool(b) => Ok(Value::Float32(if *b { 1.0 } else { 0.0 })),
            Value::String(s) => s.parse::<f32>()
                .map(Value::Float32)
                .map_err(|_| format!("Cannot convert string '{}' to float32", s)),
            _ => Err(format!("Cannot convert {:?} to float32", value)),
        }
    }
    
    fn cast_to_float64(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Float64(*n as f64)),
            Value::Int16(n) => Ok(Value::Float64(*n as f64)),
            Value::Int32(n) => Ok(Value::Float64(*n as f64)),
            Value::Int64(n) => Ok(Value::Float64(*n as f64)),
            Value::Int128(n) => Ok(Value::Float64(*n as f64)),
            Value::Uint8(n) => Ok(Value::Float64(*n as f64)),
            Value::Uint16(n) => Ok(Value::Float64(*n as f64)),
            Value::Uint32(n) => Ok(Value::Float64(*n as f64)),
            Value::Uint64(n) => Ok(Value::Float64(*n as f64)),
            Value::Uint128(n) => Ok(Value::Float64(*n as f64)),
            Value::Float32(n) => Ok(Value::Float64(*n as f64)),
            Value::Float64(n) => Ok(Value::Float64(*n)),
            Value::Bool(b) => Ok(Value::Float64(if *b { 1.0 } else { 0.0 })),
            Value::String(s) => s.parse::<f64>()
                .map(Value::Float64)
                .map_err(|_| format!("Cannot convert string '{}' to float64", s)),
            _ => Err(format!("Cannot convert {:?} to float64", value)),
        }
    }
    
    fn cast_to_char(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Int8(n) => Ok(Value::Char(*n as u8 as char)),
            Value::Int16(n) => Ok(Value::Char(*n as u8 as char)),
            Value::Int32(n) => Ok(Value::Char(*n as u8 as char)),
            Value::Int64(n) => Ok(Value::Char(*n as u8 as char)),
            Value::Uint8(n) => Ok(Value::Char(*n as char)),
            Value::Uint16(n) => Ok(Value::Char(*n as u8 as char)),
            Value::Uint32(n) => Ok(Value::Char(char::from_u32(*n).unwrap_or('\0'))),
            Value::Char(c) => Ok(Value::Char(*c)),
            Value::String(s) => {
                if s.len() == 1 {
                    Ok(Value::Char(s.chars().next().unwrap()))
                } else {
                    Err(format!("Cannot convert string '{}' to char (must be single character)", s))
                }
            }
            _ => Err(format!("Cannot convert {:?} to char", value)),
        }
    }
    
    fn cast_to_string(&mut self, value: &Value) -> Result<Value, String> {
        if let Value::StructInstance { struct_name, fields } = value {
            if let Some(struct_def) = self.structs.get(struct_name).cloned() {
                for converter in &struct_def.converters {
                    if converter.target_type == Type::String {
                        self.environment.push_scope();
                        
                        let old_instance = self.current_struct_instance.clone();
                        let old_struct_name = self.current_struct_name.clone();
                        self.current_struct_instance = Some(fields.clone());
                        self.current_struct_name = Some(struct_name.clone());
                        
                        let mut result = Value::Void;
                        for statement in &converter.body {
                            match self.execute_statement(statement)? {
                                ControlFlow::Return(val) => {
                                    result = val;
                                    break;
                                }
                                ControlFlow::Break | ControlFlow::Continue => {
                                    self.environment.pop_scope();
                                    self.current_struct_instance = old_instance;
                                    self.current_struct_name = old_struct_name;
                                    return Err("Cannot use break/continue in converter".to_string());
                                }
                                ControlFlow::None => {}
                            }
                        }
                        
                        self.current_struct_instance = old_instance;
                        self.current_struct_name = old_struct_name;
                        self.environment.pop_scope();
                        
                        return Ok(result);
                    }
                }
            }
        }
        
        Ok(Value::String(value.to_string()))
    }
    
    fn cast_to_bool(&mut self, value: &Value) -> Result<Value, String> {
        match value {
            Value::Bool(b) => Ok(Value::Bool(*b)),
            Value::Int8(n) => Ok(Value::Bool(*n != 0)),
            Value::Int16(n) => Ok(Value::Bool(*n != 0)),
            Value::Int32(n) => Ok(Value::Bool(*n != 0)),
            Value::Int64(n) => Ok(Value::Bool(*n != 0)),
            Value::Int128(n) => Ok(Value::Bool(*n != 0)),
            Value::Uint8(n) => Ok(Value::Bool(*n != 0)),
            Value::Uint16(n) => Ok(Value::Bool(*n != 0)),
            Value::Uint32(n) => Ok(Value::Bool(*n != 0)),
            Value::Uint64(n) => Ok(Value::Bool(*n != 0)),
            Value::Uint128(n) => Ok(Value::Bool(*n != 0)),
            Value::Float32(n) => Ok(Value::Bool(*n != 0.0)),
            Value::Float64(n) => Ok(Value::Bool(*n != 0.0)),
            Value::String(s) => {
                match s.to_lowercase().as_str() {
                    "true" => Ok(Value::Bool(true)),
                    "false" => Ok(Value::Bool(false)),
                    _ => Err(format!("Cannot convert string '{}' to bool", s)),
                }
            }
            _ => Err(format!("Cannot convert {:?} to bool", value)),
        }
    }
    
    fn evaluate_binary_op(&mut self, left: &Value, op: &BinaryOperator, right: &Value) -> Result<Value, String> {
        if let (Value::Int32(l), Value::Int32(r)) = (left, right) {
            return match op {
                BinaryOperator::Add => Ok(Value::Int32(l.wrapping_add(*r))),
                BinaryOperator::Subtract => Ok(Value::Int32(l.wrapping_sub(*r))),
                BinaryOperator::Multiply => Ok(Value::Int32(l.wrapping_mul(*r))),
                BinaryOperator::Divide => {
                    if *r == 0 {
                        return Err("Division by zero".to_string());
                    }
                    Ok(Value::Int32(l / r))
                }
                BinaryOperator::Modulo => {
                    if *r == 0 {
                        return Err("Modulo by zero".to_string());
                    }
                    Ok(Value::Int32(l % r))
                }
                BinaryOperator::Potentiate => {
                    if *r == 0 {
                        Ok(Value::Int32(1))
                    } else {
                        let mut result = 1i32;
                        for _ in 0..*r {
                            result = result.wrapping_mul(*l);
                        }
                        Ok(Value::Int32(result))
                    }
                },
                BinaryOperator::Less => Ok(Value::Bool(l < r)),
                BinaryOperator::LessEqual => Ok(Value::Bool(l <= r)),
                BinaryOperator::Greater => Ok(Value::Bool(l > r)),
                BinaryOperator::GreaterEqual => Ok(Value::Bool(l >= r)),
                BinaryOperator::Equal => Ok(Value::Bool(l == r)),
                BinaryOperator::NotEqual => Ok(Value::Bool(l != r)),
                BinaryOperator::And => Ok(Value::Bool(*l != 0 && *r != 0)),
                BinaryOperator::Or => Ok(Value::Bool(*l != 0 || *r != 0)),
            };
        }
        
        if let Value::StructInstance { struct_name, fields } = left {
            let operator_str = match op {
                BinaryOperator::Add => "+",
                BinaryOperator::Subtract => "-",
                BinaryOperator::Multiply => "*",
                BinaryOperator::Divide => "/",
                BinaryOperator::Modulo => "%",
                BinaryOperator::Equal => "==",
                BinaryOperator::NotEqual => "!=",
                BinaryOperator::Less => "<",
                BinaryOperator::LessEqual => "<=",
                BinaryOperator::Greater => ">",
                BinaryOperator::GreaterEqual => ">=",
                BinaryOperator::And => "&&",
                BinaryOperator::Or => "||",
                BinaryOperator::Potentiate => "**",
            };
            
            if let Some(struct_def) = self.structs.get(struct_name).cloned() {
                for operator_overload in &struct_def.operators {
                    if operator_overload.operator == operator_str {
                        let param_type_matches = match &operator_overload.parameter.param_type {
                            Type::Float32 => matches!(right, Value::Float32(_) | Value::Float64(_)),
                            Type::Float64 => matches!(right, Value::Float64(_)),
                            Type::Int32 => matches!(right, Value::Int32(_)),
                            Type::Custom(type_name) => {
                                if let Value::StructInstance { struct_name, .. } = right {
                                    struct_name == type_name
                                } else {
                                    false
                                }
                            }
                            _ => true,
                        };
                        
                        if !param_type_matches {
                            continue;
                        }

                        self.environment.push_scope();
                        
                        self.environment.define(operator_overload.parameter.name.clone(), right.clone());

                        let old_instance = self.current_struct_instance.clone();
                        let old_struct_name = self.current_struct_name.clone();
                        self.current_struct_instance = Some(fields.clone());
                        self.current_struct_name = Some(struct_name.clone());

                        let mut result = Value::Void;
                        for statement in &operator_overload.body {
                            match self.execute_statement(statement)? {
                                ControlFlow::Return(val) => {
                                    result = val;
                                    break;
                                }
                                ControlFlow::Break | ControlFlow::Continue => {
                                    self.environment.pop_scope();
                                    self.current_struct_instance = old_instance;
                                    self.current_struct_name = old_struct_name;
                                    return Err("Cannot use break/continue in operator".to_string());
                                }
                                ControlFlow::None => {}
                            }
                        }
                        
                        self.current_struct_instance = old_instance;
                        self.current_struct_name = old_struct_name;
                        self.environment.pop_scope();
                        
                        return Ok(result);
                    }
                }
            }
        }

        let is_commutative = matches!(op, 
            BinaryOperator::Add | 
            BinaryOperator::Multiply | 
            BinaryOperator::Equal | 
            BinaryOperator::NotEqual |
            BinaryOperator::And |
            BinaryOperator::Or
        );
        
        if is_commutative {
            if let Value::StructInstance { struct_name, fields } = right {
                let operator_str = match op {
                    BinaryOperator::Add => "+",
                    BinaryOperator::Multiply => "*",
                    BinaryOperator::Equal => "==",
                    BinaryOperator::NotEqual => "!=",
                    BinaryOperator::And => "&&",
                    BinaryOperator::Or => "||",
                    _ => unreachable!(),
                };
                
                if let Some(struct_def) = self.structs.get(struct_name).cloned() {
                    for operator_overload in &struct_def.operators {
                        if operator_overload.operator == operator_str {
                            let param_type_matches = match &operator_overload.parameter.param_type {
                                Type::Float32 => matches!(left, Value::Float32(_) | Value::Float64(_)),
                                Type::Float64 => matches!(left, Value::Float64(_)),
                                Type::Int32 => matches!(left, Value::Int32(_)),
                                Type::Custom(type_name) => {
                                    if let Value::StructInstance { struct_name, .. } = left {
                                        struct_name == type_name
                                    } else {
                                        false
                                    }
                                }
                                _ => true,
                            };
                            
                            if !param_type_matches {
                                continue;
                            }
                            
                            self.environment.push_scope();
                            
                            self.environment.define(operator_overload.parameter.name.clone(), left.clone());
                            
                            let old_instance = self.current_struct_instance.clone();
                            let old_struct_name = self.current_struct_name.clone();
                            self.current_struct_instance = Some(fields.clone());
                            self.current_struct_name = Some(struct_name.clone());
                            
                            let mut result = Value::Void;
                            for statement in &operator_overload.body {
                                match self.execute_statement(statement)? {
                                    ControlFlow::Return(val) => {
                                        result = val;
                                        break;
                                    }
                                    ControlFlow::Break | ControlFlow::Continue => {
                                        self.environment.pop_scope();
                                        self.current_struct_instance = old_instance;
                                        self.current_struct_name = old_struct_name;
                                        return Err("Cannot use break/continue in operator".to_string());
                                    }
                                    ControlFlow::None => {}
                                }
                            }
                            
                            self.current_struct_instance = old_instance;
                            self.current_struct_name = old_struct_name;
                            self.environment.pop_scope();
                            
                            return Ok(result);
                        }
                    }
                }
            }
        }

        if self.is_numeric(left) && self.is_numeric(right) {
            let left_is_float = self.is_float(left);
            let right_is_float = self.is_float(right);
            
            if left_is_float || right_is_float {
                let use_f64 = matches!(left, Value::Float64(_)) || matches!(right, Value::Float64(_));
                
                if use_f64 {
                    let l = self.to_f64(left).ok_or("Cannot convert to float64")?;
                    let r = self.to_f64(right).ok_or("Cannot convert to float64")?;
                    
                    return match op {
                        BinaryOperator::Add => Ok(Value::Float64(l + r)),
                        BinaryOperator::Subtract => Ok(Value::Float64(l - r)),
                        BinaryOperator::Multiply => Ok(Value::Float64(l * r)),
                        BinaryOperator::Divide => {
                            if r == 0.0 {
                                Err("Division by zero".to_string())
                            } else {
                                Ok(Value::Float64(l / r))
                            }
                        }
                        BinaryOperator::Modulo => Ok(Value::Float64(l % r)),
                        BinaryOperator::Potentiate => Ok(Value::Float64(l.powf(r))),
                        BinaryOperator::Equal => Ok(Value::Bool(l == r)),
                        BinaryOperator::NotEqual => Ok(Value::Bool(l != r)),
                        BinaryOperator::Less => Ok(Value::Bool(l < r)),
                        BinaryOperator::LessEqual => Ok(Value::Bool(l <= r)),
                        BinaryOperator::Greater => Ok(Value::Bool(l > r)),
                        BinaryOperator::GreaterEqual => Ok(Value::Bool(l >= r)),
                        BinaryOperator::And => Ok(Value::Bool(left.is_truthy() && right.is_truthy())),
                        BinaryOperator::Or => Ok(Value::Bool(left.is_truthy() || right.is_truthy())),
                    };
                } else {
                    let l = self.to_f32(left).ok_or("Cannot convert to float32")?;
                    let r = self.to_f32(right).ok_or("Cannot convert to float32")?;
                    
                    return match op {
                        BinaryOperator::Add => Ok(Value::Float32(l + r)),
                        BinaryOperator::Subtract => Ok(Value::Float32(l - r)),
                        BinaryOperator::Multiply => Ok(Value::Float32(l * r)),
                        BinaryOperator::Divide => {
                            if r == 0.0 {
                                Err("Division by zero".to_string())
                            } else {
                                Ok(Value::Float32(l / r))
                            }
                        }
                        BinaryOperator::Potentiate => Ok(Value::Float32(l.powf(r))),
                        BinaryOperator::Modulo => Ok(Value::Float32(l % r)),
                        BinaryOperator::Equal => Ok(Value::Bool(l == r)),
                        BinaryOperator::NotEqual => Ok(Value::Bool(l != r)),
                        BinaryOperator::Less => Ok(Value::Bool(l < r)),
                        BinaryOperator::LessEqual => Ok(Value::Bool(l <= r)),
                        BinaryOperator::Greater => Ok(Value::Bool(l > r)),
                        BinaryOperator::GreaterEqual => Ok(Value::Bool(l >= r)),
                        BinaryOperator::And => Ok(Value::Bool(left.is_truthy() && right.is_truthy())),
                        BinaryOperator::Or => Ok(Value::Bool(left.is_truthy() || right.is_truthy())),
                    };
                }
            }
            
            if !left_is_float && !right_is_float {
                let l = self.to_i64(left).ok_or("Cannot convert to i64")?;
                let r = self.to_i64(right).ok_or("Cannot convert to i64")?;
                
                return match op {
                    BinaryOperator::Add => Ok(Value::Int64(l + r)),
                    BinaryOperator::Subtract => Ok(Value::Int64(l - r)),
                    BinaryOperator::Multiply => Ok(Value::Int64(l * r)),
                    BinaryOperator::Divide => {
                        if r == 0 {
                            Err("Division by zero".to_string())
                        } else {
                            Ok(Value::Int64(l / r))
                        }
                    }
                    BinaryOperator::Modulo => {
                        if r == 0 {
                            Err("Modulo by zero".to_string())
                        } else {
                            Ok(Value::Int64(l % r))
                        }
                    }
                    BinaryOperator::Potentiate => {
                        if r < 0 {
                            Err("Negative exponent not supported for integers".to_string())
                        } else {
                            let mut result = 1i64;
                            for _ in 0..r {
                                result = result.wrapping_mul(l);
                            }
                            Ok(Value::Int64(result))
                        }
                    }
                    BinaryOperator::Equal => Ok(Value::Bool(l == r)),
                    BinaryOperator::NotEqual => Ok(Value::Bool(l != r)),
                    BinaryOperator::Less => Ok(Value::Bool(l < r)),
                    BinaryOperator::LessEqual => Ok(Value::Bool(l <= r)),
                    BinaryOperator::Greater => Ok(Value::Bool(l > r)),
                    BinaryOperator::GreaterEqual => Ok(Value::Bool(l >= r)),
                    BinaryOperator::And => Ok(Value::Bool(left.is_truthy() && right.is_truthy())),
                    BinaryOperator::Or => Ok(Value::Bool(left.is_truthy() || right.is_truthy())),
                };
            }
        }
        
        match (left, right) {
            (Value::Int32(l), Value::Int32(r)) => {
                match op {
                    BinaryOperator::Add => Ok(Value::Int32(l + r)),
                    BinaryOperator::Subtract => Ok(Value::Int32(l - r)),
                    BinaryOperator::Multiply => Ok(Value::Int32(l * r)),
                    BinaryOperator::Divide => {
                        if *r == 0 {
                            Err("Division by zero".to_string())
                        } else {
                            Ok(Value::Int32(l / r))
                        }
                    }
                    BinaryOperator::Modulo => {
                        if *r == 0 {
                            Err("Modulo by zero".to_string())
                        } else {
                            Ok(Value::Int32(l % r))
                        }
                    }
                    BinaryOperator::Potentiate => {
                        if *r < 0 {
                            Err("Negative exponent not supported for integers".to_string())
                        } else {
                            let mut result = 1i32;
                            for _ in 0..*r {
                                result = result.wrapping_mul(*l);
                            }
                            Ok(Value::Int32(result))
                        }
                    }
                    BinaryOperator::Equal => Ok(Value::Bool(l == r)),
                    BinaryOperator::NotEqual => Ok(Value::Bool(l != r)),
                    BinaryOperator::Less => Ok(Value::Bool(l < r)),
                    BinaryOperator::LessEqual => Ok(Value::Bool(l <= r)),
                    BinaryOperator::Greater => Ok(Value::Bool(l > r)),
                    BinaryOperator::GreaterEqual => Ok(Value::Bool(l >= r)),
                    BinaryOperator::And => Ok(Value::Bool(left.is_truthy() && right.is_truthy())),
                    BinaryOperator::Or => Ok(Value::Bool(left.is_truthy() || right.is_truthy())),
                }
            }
            (Value::Float64(l), Value::Float64(r)) => {
                match op {
                    BinaryOperator::Add => Ok(Value::Float64(l + r)),
                    BinaryOperator::Subtract => Ok(Value::Float64(l - r)),
                    BinaryOperator::Multiply => Ok(Value::Float64(l * r)),
                    BinaryOperator::Divide => {
                        if *r == 0.0 {
                            Err("Division by zero".to_string())
                        } else {
                            Ok(Value::Float64(l / r))
                        }
                    }
                    BinaryOperator::Potentiate => Ok(Value::Float64(l.powf(*r))),
                    BinaryOperator::Modulo => Ok(Value::Float64(l % r)),
                    BinaryOperator::Equal => Ok(Value::Bool(l == r)),
                    BinaryOperator::NotEqual => Ok(Value::Bool(l != r)),
                    BinaryOperator::Less => Ok(Value::Bool(l < r)),
                    BinaryOperator::LessEqual => Ok(Value::Bool(l <= r)),
                    BinaryOperator::Greater => Ok(Value::Bool(l > r)),
                    BinaryOperator::GreaterEqual => Ok(Value::Bool(l >= r)),
                    BinaryOperator::And => Ok(Value::Bool(left.is_truthy() && right.is_truthy())),
                    BinaryOperator::Or => Ok(Value::Bool(left.is_truthy() || right.is_truthy())),
                }
            }
            (Value::Float32(l), Value::Float32(r)) => {
                match op {
                    BinaryOperator::Add => Ok(Value::Float32(l + r)),
                    BinaryOperator::Subtract => Ok(Value::Float32(l - r)),
                    BinaryOperator::Multiply => Ok(Value::Float32(l * r)),
                    BinaryOperator::Divide => {
                        if *r == 0.0 {
                            Err("Division by zero".to_string())
                        } else {
                            Ok(Value::Float32(l / r))
                        }
                    }
                    BinaryOperator::Potentiate => Ok(Value::Float32(l.powf(*r))),
                    BinaryOperator::Modulo => Ok(Value::Float32(l % r)),
                    BinaryOperator::Equal => Ok(Value::Bool(l == r)),
                    BinaryOperator::NotEqual => Ok(Value::Bool(l != r)),
                    BinaryOperator::Less => Ok(Value::Bool(l < r)),
                    BinaryOperator::LessEqual => Ok(Value::Bool(l <= r)),
                    BinaryOperator::Greater => Ok(Value::Bool(l > r)),
                    BinaryOperator::GreaterEqual => Ok(Value::Bool(l >= r)),
                    BinaryOperator::And => Ok(Value::Bool(left.is_truthy() && right.is_truthy())),
                    BinaryOperator::Or => Ok(Value::Bool(left.is_truthy() || right.is_truthy())),
                }
            }
            (Value::Bool(l), Value::Bool(r)) => {
                match op {
                    BinaryOperator::And => Ok(Value::Bool(*l && *r)),
                    BinaryOperator::Or => Ok(Value::Bool(*l || *r)),
                    BinaryOperator::Equal => Ok(Value::Bool(l == r)),
                    BinaryOperator::NotEqual => Ok(Value::Bool(l != r)),
                    _ => Err(format!("Invalid operation {:?} for booleans", op)),
                }
            }
            (Value::String(l), Value::String(r)) => {
                match op {
                    BinaryOperator::Add => Ok(Value::String(format!("{}{}", l, r))),
                    BinaryOperator::Equal => Ok(Value::Bool(l == r)),
                    BinaryOperator::NotEqual => Ok(Value::Bool(l != r)),
                    _ => Err(format!("Invalid operation {:?} for strings", op)),
                }
            }
            (Value::Array(l), Value::Array(r)) => {
                match op {
                    BinaryOperator::Equal => {
                        let l_borrowed = l.borrow();
                        let r_borrowed = r.borrow();
                        if l_borrowed.len() != r_borrowed.len() {
                            Ok(Value::Bool(false))
                        } else {
                            let mut equal = true;
                            for (left_elem, right_elem) in l_borrowed.iter().zip(r_borrowed.iter()) {
                                let elem_result = self.evaluate_binary_op(left_elem, &BinaryOperator::Equal, right_elem)?;
                                if let Value::Bool(is_equal) = elem_result {
                                    if !is_equal {
                                        equal = false;
                                        break;
                                    }
                                } else {
                                    return Err("Array element comparison did not return boolean".to_string());
                                }
                            }
                            Ok(Value::Bool(equal))
                        }
                    }
                    BinaryOperator::NotEqual => {
                        let equal_result = self.evaluate_binary_op(left, &BinaryOperator::Equal, right)?;
                        if let Value::Bool(is_equal) = equal_result {
                            Ok(Value::Bool(!is_equal))
                        } else {
                            Err("Array equality comparison did not return boolean".to_string())
                        }
                    }
                    _ => Err(format!("Invalid operation {:?} for arrays", op)),
                }
            }
            _ => Err(format!("Type mismatch in binary operation: {:?} {:?} {:?}", left, op, right)),
        }
    }
    
    fn evaluate_unary_op(&self, op: &UnaryOperator, operand: &Value) -> Result<Value, String> {
        match op {
            UnaryOperator::Not => Ok(Value::Bool(!operand.is_truthy())),
            UnaryOperator::Negate => {
                match operand {
                    Value::Int32(n) => Ok(Value::Int32(-n)),
                    Value::Int64(n) => Ok(Value::Int64(-n)),
                    Value::Int128(n) => Ok(Value::Int128(-n)),
                    Value::Float32(n) => Ok(Value::Float32(-n)),
                    Value::Float64(n) => Ok(Value::Float64(-n)),
                    _ => Err(format!("Cannot negate {:?}", operand)),
                }
            }
        }
    }
    
    fn call_function(&mut self, name: &str, arguments: &[Expression]) -> Result<Value, String> {
        let mut arg_values = Vec::new();
        for arg in arguments {
            arg_values.push(self.evaluate_expression(arg)?);
        }
        
        self.call_function_with_values(name, arg_values)
    }
    
    fn call_function_with_values(&mut self, name: &str, arg_values: Vec<Value>) -> Result<Value, String> {
        
        if name.starts_with("Util::ArrayList<") && name.ends_with(">") {
            return self.construct_array_list(arg_values);
        }
        
        if let Some(struct_def) = self.structs.get(name).cloned() {
            return self.construct_struct(&struct_def, arg_values);
        }
        
        match name {
            "println" => {
                let converted_args: Result<Vec<Value>, String> = arg_values.iter()
                    .map(|arg| {
                        if matches!(arg, Value::StructInstance { .. }) {
                            self.cast_to_string(arg)
                        } else {
                            Ok(arg.clone())
                        }
                    })
                    .collect();
                builtins::println(converted_args?)
            }
            "print" => {
                let converted_args: Result<Vec<Value>, String> = arg_values.iter()
                    .map(|arg| {
                        if matches!(arg, Value::StructInstance { .. }) {
                            self.cast_to_string(arg)
                        } else {
                            Ok(arg.clone())
                        }
                    })
                    .collect();
                builtins::print(converted_args?)
            }
            "type" => builtins::type_of(arg_values),
            _ => {
                if let Some(func) = self.functions.get(name).cloned() {
                    self.execute_function_with_args(&func, arg_values)
                } else {
                    Err(format!("Undefined function: {}", name))
                }
            }
        }
    }
    
    fn construct_struct(&mut self, struct_def: &StructDefinition, arg_values: Vec<Value>) -> Result<Value, String> {
        let matching_constructor = struct_def.methods.iter()
            .find(|m| {
                m.name == struct_def.name &&
                m.parameters.len() == arg_values.len()
            });
        
        if let Some(constructor) = matching_constructor {
            if constructor.body.is_empty() && struct_def.name.contains("::") {
                return self.construct_native_struct(&struct_def.name, arg_values);
            }
            
            let mut fields = HashMap::new();
            
            for member in &struct_def.data_members {  
                let default_val = if let Some(ref def_expr) = member.default_value {
                    self.evaluate_expression(def_expr)?
                } else {
                    Value::Int32(0)
                };
                fields.insert(member.name.clone(), default_val);
            }
            
            let mut instance_fields = fields.clone();
            
            if constructor.is_default_constructor {
                for (i, param) in constructor.parameters.iter().enumerate() {
                    if i < arg_values.len() {
                        instance_fields.insert(param.name.clone(), arg_values[i].clone());
                    }
                }
            } else {
                self.environment.push_scope();

                for (i, param) in constructor.parameters.iter().enumerate() {
                    if i < arg_values.len() {
                        self.environment.define(param.name.clone(), arg_values[i].clone());
                    }
                }
                 
                let old_instance = self.current_struct_instance.clone();
                let old_struct_name = self.current_struct_name.clone();
                self.current_struct_instance = Some(instance_fields.clone());
                self.current_struct_name = Some(struct_def.name.clone());
                
                for statement in &constructor.body {
                    match self.execute_statement(statement)? {
                        ControlFlow::Return(val) => {
                            self.environment.pop_scope();
                            self.current_struct_instance = old_instance;
                            self.current_struct_name = old_struct_name;
                            return Ok(val);
                        }
                        ControlFlow::Break | ControlFlow::Continue => {
                            self.environment.pop_scope();
                            self.current_struct_instance = old_instance;
                            self.current_struct_name = old_struct_name;
                            return Err("Cannot use break/continue in constructor".to_string());
                        }
                        ControlFlow::None => {}
                    }
                }
                
                if let Some(ref modified_fields) = self.current_struct_instance {
                    instance_fields = modified_fields.clone();
                }
                
                self.current_struct_instance = old_instance;
                self.current_struct_name = old_struct_name;
                self.environment.pop_scope();
            }
            
            Ok(Value::StructInstance {
                struct_name: struct_def.name.clone(),
                fields: instance_fields,
            })
        } else {
            Err(format!("No matching constructor found for struct '{}' with {} arguments", 
                struct_def.name, arg_values.len()))
        }
    }
    
    fn construct_native_struct(&mut self, struct_name: &str, arg_values: Vec<Value>) -> Result<Value, String> {
        match struct_name {
            _ => Err(format!("Unknown native struct: {}", struct_name)),
        }
    }
    
    fn call_native_method(
        &mut self,
        struct_name: &str,
        handle_id: usize,
        method_name: &str,
        arguments: &[Expression],
    ) -> Result<Value, String> {
        let mut arg_values = Vec::new();
        for arg in arguments {
            arg_values.push(self.evaluate_expression(arg)?);
        }
        
        match (struct_name, method_name) {
            _ => Err(format!("Unknown native method: {}::{}", struct_name, method_name)),
        }
    }
    
    fn construct_array_list(&mut self, arg_values: Vec<Value>) -> Result<Value, String> {
        let initial_capacity = if arg_values.is_empty() {
            10
        } else if arg_values.len() == 1 {
            match &arg_values[0] {
                Value::Int32(cap) => *cap,
                _ => return Err("ArrayList constructor expects int32 capacity".to_string()),
            }
        } else {
            return Err("ArrayList constructor expects 0 or 1 arguments".to_string());
        };
        
        let mut fields = HashMap::new();
        fields.insert("_data".to_string(), Value::Array(Rc::new(RefCell::new(Vec::new()))));
        fields.insert("_size".to_string(), Value::Int32(0));
        fields.insert("_capacity".to_string(), Value::Int32(initial_capacity));
        
        Ok(Value::StructInstance {
            struct_name: "Util::ArrayList".to_string(),
            fields,
        })
    }
    
    fn call_arraylist_method(
        &mut self,
        instance_fields: &HashMap<String, Value>,
        method_name: &str,
        arguments: &[Expression],
    ) -> Result<Value, String> {
        match method_name {
            "add" => {
                if arguments.len() != 1 {
                    return Err("ArrayList.add() expects 1 argument".to_string());
                }
                
                let item = self.evaluate_expression(&arguments[0])?;
                
                let data_array = instance_fields.get("_data")
                    .ok_or_else(|| "ArrayList missing _data field".to_string())?;
                
                if let Value::Array(arr_ref) = data_array {
                    arr_ref.borrow_mut().push(item);
                    Ok(Value::Void)
                } else {
                    Err("ArrayList internal structure corrupted".to_string())
                }
            }
            "remove" => {
                if arguments.len() != 1 {
                    return Err("ArrayList.remove() expects 1 argument".to_string());
                }
                
                let index_val = self.evaluate_expression(&arguments[0])?;
                let index = match index_val {
                    Value::Int32(i) => i as usize,
                    _ => return Err("ArrayList.remove() expects int32 index".to_string()),
                };
                
                let data_array = instance_fields.get("_data")
                    .ok_or_else(|| "ArrayList missing _data field".to_string())?;
                
                if let Value::Array(arr_ref) = data_array {
                    let mut arr = arr_ref.borrow_mut();
                    if index >= arr.len() {
                        return Err(format!("Index {} out of bounds for ArrayList of size {}", index, arr.len()));
                    }
                    arr.remove(index);
                    Ok(Value::Void)
                } else {
                    Err("ArrayList internal structure corrupted".to_string())
                }
            }
            "size" => {
                if !arguments.is_empty() {
                    return Err("ArrayList.size() expects no arguments".to_string());
                }
                
                let data_array = instance_fields.get("_data")
                    .ok_or_else(|| "ArrayList missing _data field".to_string())?;
                
                if let Value::Array(arr_ref) = data_array {
                    Ok(Value::Int32(arr_ref.borrow().len() as i32))
                } else {
                    Err("ArrayList internal structure corrupted".to_string())
                }
            }
            "at" => {
                if arguments.len() != 1 {
                    return Err("ArrayList.at() expects 1 argument".to_string());
                }
                
                let index_val = self.evaluate_expression(&arguments[0])?;
                let index = match index_val {
                    Value::Int32(i) => i as usize,
                    _ => { return Err("ArrayList.at() expects int32 index".to_string()); }
                };
                
                let data_array = instance_fields.get("_data")
                    .ok_or_else(|| "ArrayList missing _data field".to_string())?;
                
                if let Value::Array(arr_ref) = data_array {
                    let arr = arr_ref.borrow();
                    arr.get(index)
                        .cloned()
                        .ok_or_else(|| format!("Index {} out of bounds for ArrayList of size {}", index, arr.len()))
                } else {
                    Err("ArrayList internal structure corrupted".to_string())
                }
            }
            "clear" => {
                if !arguments.is_empty() {
                    return Err("ArrayList.clear() expects no arguments".to_string());
                }
                
                let data_array = instance_fields.get("_data")
                    .ok_or_else(|| "ArrayList missing _data field".to_string())?;
                
                if let Value::Array(arr_ref) = data_array {
                    arr_ref.borrow_mut().clear();
                    Ok(Value::Void)
                } else {
                    Err("ArrayList internal structure corrupted".to_string())
                }
            }
            _ => Err(format!("Unknown ArrayList method: {}", method_name)),
        }
    }
    
    fn call_struct_method(
        &mut self,
        struct_name: &str,
        instance_fields: &HashMap<String, Value>,
        method_name: &str,
        arguments: &[Expression],
    ) -> Result<Value, String> {
        if struct_name == "Util::ArrayList" || struct_name.starts_with("Util::ArrayList<") {
            return self.call_arraylist_method(instance_fields, method_name, arguments);
        }
        
        let struct_def = self.structs.get(struct_name)
            .ok_or_else(|| format!("Unknown struct: {}", struct_name))?
            .clone();
        
        let method = struct_def.methods.iter()
            .find(|m| m.name == method_name && m.parameters.len() == arguments.len())
            .ok_or_else(|| format!("Method '{}' not found on struct '{}'", method_name, struct_name))?;
        
        if !method.is_exported {
            let is_internal_call = self.current_struct_instance.is_some();
            
            if !is_internal_call {
                return Err(format!("Method '{}' is private and cannot be called from outside struct '{}'", 
                    method_name, struct_name));
            }
        }
        
        let mut arg_values = Vec::new();
        for arg in arguments {
            arg_values.push(self.evaluate_expression(arg)?);
        }
        
        self.environment.push_scope();
        
        for (i, param) in method.parameters.iter().enumerate() {
            if i < arg_values.len() {
                self.environment.define(param.name.clone(), arg_values[i].clone());
            }
        }
        
        let old_instance = self.current_struct_instance.clone();
        let old_struct_name = self.current_struct_name.clone();
        self.current_struct_instance = Some(instance_fields.clone());
        self.current_struct_name = Some(struct_name.to_string());
        
        let mut result = Value::Void;
        for statement in &method.body {
            match self.execute_statement(statement)? {
                ControlFlow::Return(val) => {
                    result = val;
                    break;
                }
                ControlFlow::Break | ControlFlow::Continue => {
                    self.environment.pop_scope();
                    self.current_struct_instance = old_instance;
                    self.current_struct_name = old_struct_name;
                    return Err("Cannot use break/continue in method".to_string());
                }
                ControlFlow::None => {}
            }
        }
        
        self.current_struct_instance = old_instance;
        self.current_struct_name = old_struct_name;
        self.environment.pop_scope();
        
        Ok(result)
    }
    
    fn call_native_static_method(&self, struct_name: &str, method_name: &str, _arguments: Vec<Value>) -> Result<Value, String> {
        match (struct_name, method_name) {
            _ => Err(format!("Unknown native static method: {}::{}", struct_name, method_name))
        }
    }
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new(std::path::PathBuf::from("."))
    }
}

enum ControlFlow {
    None,
    Return(Value),
    Break,
    Continue,
}
