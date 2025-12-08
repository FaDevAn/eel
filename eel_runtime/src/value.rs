use std::{
    fmt,
    collections::HashMap,
    rc::Rc,
    cell::RefCell,
};

#[derive(Clone, Debug)]
pub enum Value {
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    Int128(i128),
    Uint8(u8),
    Uint16(u16),
    Uint32(u32),
    Uint64(u64),
    Uint128(u128),
    Float32(f32),
    Float64(f64),
    Char(char),
    String(String),
    Bool(bool),
    Array(Rc<RefCell<Vec<Value>>>),
    StructInstance {
        struct_name: String,
        fields: HashMap<String, Value>,
    },
    NativeHandle {
        struct_name: String,
        handle_id: usize,
    },
    Void,
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Int8(a), Value::Int8(b)) => a == b,
            (Value::Int16(a), Value::Int16(b)) => a == b,
            (Value::Int32(a), Value::Int32(b)) => a == b,
            (Value::Int64(a), Value::Int64(b)) => a == b,
            (Value::Int128(a), Value::Int128(b)) => a == b,
            (Value::Uint8(a), Value::Uint8(b)) => a == b,
            (Value::Uint16(a), Value::Uint16(b)) => a == b,
            (Value::Uint32(a), Value::Uint32(b)) => a == b,
            (Value::Uint64(a), Value::Uint64(b)) => a == b,
            (Value::Uint128(a), Value::Uint128(b)) => a == b,
            (Value::Float32(a), Value::Float32(b)) => a == b,
            (Value::Float64(a), Value::Float64(b)) => a == b,
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Array(a), Value::Array(b)) => {
                let a_borrowed = a.borrow();
                let b_borrowed = b.borrow();
                *a_borrowed == *b_borrowed
            }
            (Value::StructInstance { struct_name: sn1, fields: f1 }, 
             Value::StructInstance { struct_name: sn2, fields: f2 }) => {
                sn1 == sn2 && f1 == f2
            }
            (Value::NativeHandle { struct_name: sn1, handle_id: h1 },
             Value::NativeHandle { struct_name: sn2, handle_id: h2 }) => {
                sn1 == sn2 && h1 == h2
            }
            (Value::Void, Value::Void) => true,
            _ => false,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Int8(n) => write!(f, "{}", n),
            Value::Int16(n) => write!(f, "{}", n),
            Value::Int32(n) => write!(f, "{}", n),
            Value::Int64(n) => write!(f, "{}", n),
            Value::Int128(n) => write!(f, "{}", n),
            Value::Uint8(n) => write!(f, "{}", n),
            Value::Uint16(n) => write!(f, "{}", n),
            Value::Uint32(n) => write!(f, "{}", n),
            Value::Uint64(n) => write!(f, "{}", n),
            Value::Uint128(n) => write!(f, "{}", n),
            Value::Float32(n) => {
                if n.is_nan() {
                    write!(f, "nan")
                } else if n.is_infinite() {
                    if *n > 0.0 {
                        write!(f, "inf")
                    } else {
                        write!(f, "-inf")
                    }
                } else if n.fract() == 0.0 && n.abs() < 1e10 {
                    write!(f, "{:.1}", n)
                } else {
                    let formatted = format!("{:.7}", n);
                    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
                    write!(f, "{}", trimmed)
                }
            }
            Value::Float64(n) => {
                if n.is_nan() {
                    write!(f, "nan")
                } else if n.is_infinite() {
                    if *n > 0.0 {
                        write!(f, "inf")
                    } else {
                        write!(f, "-inf")
                    }
                } else if n.fract() == 0.0 && n.abs() < 1e10 {
                    write!(f, "{:.1}", n)
                } else {
                    let formatted = format!("{:.15}", n);
                    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
                    write!(f, "{}", trimmed)
                }
            }
            Value::Char(c) => write!(f, "{}", c),
            Value::String(s) => write!(f, "{}", s),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Array(elements) => {
                write!(f, "[")?;
                let borrowed = elements.borrow();
                for (i, elem) in borrowed.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", elem)?;
                }
                write!(f, "]")
            }
            Value::StructInstance { struct_name, fields } => {
                write!(f, "{}{{", struct_name)?;
                let mut first = true;
                for (key, value) in fields {
                    if !first {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}: {}", key, value)?;
                    first = false;
                }
                write!(f, "}}")
            }
            Value::NativeHandle { struct_name, handle_id } => {
                write!(f, "{}(native:{})", struct_name, handle_id)
            }
            Value::Void => write!(f, "void"),
        }
    }
}

impl Value {
    pub fn as_int32(&self) -> Result<i32, String> {
        match self {
            Value::Int32(n) => Ok(*n),
            _ => Err(format!("Expected int32, got {:?}", self)),
        }
    }
    
    pub fn as_bool(&self) -> Result<bool, String> {
        match self {
            Value::Bool(b) => Ok(*b),
            _ => Err(format!("Expected bool, got {:?}", self)),
        }
    }
    
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Int8(n) => *n != 0,
            Value::Int16(n) => *n != 0,
            Value::Int32(n) => *n != 0,
            Value::Int64(n) => *n != 0,
            Value::Int128(n) => *n != 0,
            Value::Uint8(n) => *n != 0,
            Value::Uint16(n) => *n != 0,
            Value::Uint32(n) => *n != 0,
            Value::Uint64(n) => *n != 0,
            Value::Uint128(n) => *n != 0,
            Value::Float32(n) => *n != 0.0,
            Value::Float64(n) => *n != 0.0,
            Value::String(s) => !s.is_empty(),
            Value::Array(arr) => !arr.borrow().is_empty(),
            Value::StructInstance { .. } => true,
            Value::NativeHandle { .. } => true,
            Value::Void => false,
            _ => true,
        }
    }
}