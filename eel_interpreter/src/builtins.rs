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

pub fn abs(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("abs() takes exactly 1 argument, got {}", args.len()));
    }
    
    match &args[0] {
        Value::Int8(v) => Ok(Value::Int8(v.abs())),
        Value::Int16(v) => Ok(Value::Int16(v.abs())),
        Value::Int32(v) => Ok(Value::Int32(v.abs())),
        Value::Int64(v) => Ok(Value::Int64(v.abs())),
        Value::Int128(v) => Ok(Value::Int128(v.abs())),
        Value::Float32(v) => Ok(Value::Float32(v.abs())),
        Value::Float64(v) => Ok(Value::Float64(v.abs())),
        _ => Err("abs() argument must be an integer or float".to_string()),
    }
}

pub fn len(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("len() takes exactly 1 argument, got {}", args.len()));
    }
    
    match &args[0] {
        Value::Array(elements) => {
            let borrowed = elements.borrow();
            Ok(Value::Int64(borrowed.len() as i64))
        },
        Value::String(s) => {
            Ok(Value::Int64(s.chars().count() as i64))
        },
        _ => Err("len() argument must be an array or string".to_string()),
    }
}

pub fn string_substring(args: Vec<Value>) -> Result<Value, String> {
    if args.len() < 2 || args.len() > 3 {
        return Err(format!("substring() takes 1 or 2 arguments, got {}", args.len()));
    }

    match &args[0] {
        Value::String(s) => {
            if args.len() == 2 {
                let start = match &args[1] {
                    Value::Int8(v) => *v as usize,
                    Value::Int16(v) => *v as usize,
                    Value::Int32(v) => *v as usize,
                    Value::Int64(v) => *v as usize,
                    Value::Int128(v) => *v as usize,
                    Value::Uint8(v) => *v as usize,
                    Value::Uint16(v) => *v as usize,
                    Value::Uint32(v) => *v as usize,
                    Value::Uint64(v) => *v as usize,
                    Value::Uint128(v) => *v as usize,
                    _ => return Err("substring(start): start must be an integer value".to_string()),
                };

                let substring: String = s.chars().skip(start).collect();
                Ok(Value::String(substring))
            }
            else {
                let start = match &args[1] {
                    Value::Int8(v) => *v as usize,
                    Value::Int16(v) => *v as usize,
                    Value::Int32(v) => *v as usize,
                    Value::Int64(v) => *v as usize,
                    Value::Int128(v) => *v as usize,
                    Value::Uint8(v) => *v as usize,
                    Value::Uint16(v) => *v as usize,
                    Value::Uint32(v) => *v as usize,
                    Value::Uint64(v) => *v as usize,
                    Value::Uint128(v) => *v as usize,
                    _ => return Err("substring(start, end) start must be an integer value".to_string()),
                };

                let end = match &args[2] {
                    Value::Int8(v) => *v as usize,
                    Value::Int16(v) => *v as usize,
                    Value::Int32(v) => *v as usize,
                    Value::Int64(v) => *v as usize,
                    Value::Int128(v) => *v as usize,
                    Value::Uint8(v) => *v as usize,
                    Value::Uint16(v) => *v as usize,
                    Value::Uint32(v) => *v as usize,
                    Value::Uint64(v) => *v as usize,
                    Value::Uint128(v) => *v as usize,
                    _ => return Err("substring(start, end) end must be an integer value".to_string()),
                };

                let substring: String = s.chars().skip(start).take(end - start).collect();
                Ok(Value::String(substring))
            }
        }
        _ => Err("Method 'substring' can only be called on string values".to_string()),
    }
}

pub fn string_to_char_array(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("to_char_array() takes no arguments, got {}", args.len()));
    }

    match &args[0] {
        Value::String(s) => {
            let char_values: Vec<Value> = s.chars().map(|c| Value::Char(c)).collect();
            Ok(Value::Array(std::rc::Rc::new(std::cell::RefCell::new(char_values))))
        }
        _ => Err("Method 'to_char_array' can only be called on string values".to_string()),
    }
}

pub fn char_array_to_string(args: Vec<Value>) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!("to_string() takes no arguments, got {}", args.len()));
    }

    match &args[0] {
        Value::Array(elements) => {
            let borrowed = elements.borrow();
            let mut result = String::new();
            for element in borrowed.iter() {
                match element {
                    Value::Char(c) => result.push(*c),
                    _ => return Err("All elements in the array must be of type 'char'".to_string()),
                }
            }
            Ok(Value::String(result))
        }
        _ => Err("Method 'to_string' can only be called on char array values".to_string()),
    }
}