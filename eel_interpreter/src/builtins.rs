use eel_runtime::value::Value;

pub fn print(args: Vec<Value>) -> Result<Value, String> {
    for arg in args {
        print!("{}", arg);
    }
    Ok(Value::Void)
}

pub fn println(args: Vec<Value>) -> Result<Value, String> {
    for (i, arg) in args.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", arg);
    }
    println!();
    Ok(Value::Void)
}

pub fn type_of(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("type() takes exactly 1 argument, got {}", args.len()));
    }
    
    let type_name = match &args[0] {
        Value::Int8(_) => "int8".to_string(),
        Value::Int16(_) => "int16".to_string(),
        Value::Int32(_) => "int32".to_string(),
        Value::Int64(_) => "int64".to_string(),
        Value::Int128(_) => "int128".to_string(),
        Value::Uint8(_) => "uint8".to_string(),
        Value::Uint16(_) => "uint16".to_string(),
        Value::Uint32(_) => "uint32".to_string(),
        Value::Uint64(_) => "uint64".to_string(),
        Value::Uint128(_) => "uint128".to_string(),
        Value::Float32(_) => "float32".to_string(),
        Value::Float64(_) => "float64".to_string(),
        Value::Char(_) => "char".to_string(),
        Value::String(_) => "string".to_string(),
        Value::Bool(_) => "bool".to_string(),
        Value::Array(elements) => {
            let borrowed = elements.borrow();
            if borrowed.is_empty() {
                "unknown[]".to_string()
            } else {
                let element_type = match &borrowed[0] {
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
                    Value::StructInstance { struct_name, .. } => struct_name.as_str(),
                    Value::NativeHandle { struct_name, .. } => struct_name.as_str(),
                    Value::Void => "void",
                };
                format!("{}[]", element_type)
            }
        },
        Value::StructInstance { struct_name, .. } => struct_name.clone(),
        Value::NativeHandle { struct_name, .. } => struct_name.clone(),
        Value::Void => "void".to_string(),
    };
    
    Ok(Value::String(type_name))
}