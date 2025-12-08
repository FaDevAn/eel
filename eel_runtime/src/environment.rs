use std::collections::HashMap;
use crate::value::Value;

pub struct Environment {
    scopes: Vec<HashMap<String, Value>>,
    lookup_cache: Option<(String, usize)>,
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            scopes: vec![HashMap::new()],
            lookup_cache: None,
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
        self.lookup_cache = None;
    }

    pub fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
            self.lookup_cache = None;
        }
    }

    pub fn define(&mut self, name: String, value: Value) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, value);
        }
    }

    pub fn get(&mut self, name: &str) -> Option<Value> {
        if let Some((ref cached_name, cached_idx)) = self.lookup_cache {
            if cached_name == name && cached_idx < self.scopes.len() {
                if let Some(value) = self.scopes[cached_idx].get(name) {
                    return Some(value.clone());
                }
            }
        }
        
        for (idx, scope) in self.scopes.iter().enumerate().rev() {
            if let Some(value) = scope.get(name) {
                self.lookup_cache = Some((name.to_string(), idx));
                return Some(value.clone());
            }
        }
        None
    }

    pub fn set(&mut self, name: &str, value: Value) -> Result<(), String> {
        for (idx, scope) in self.scopes.iter_mut().enumerate().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), value);
                self.lookup_cache = Some((name.to_string(), idx));
                return Ok(());
            }
        }
        Err(format!("Undefined variable: {}", name))
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}