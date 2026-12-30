use crate::utils::error::Error;

use std::collections::HashMap;
use std::fmt::Display;

#[derive(Clone)]
pub struct Scope {
    imports: Vec<String>,
    variables: HashMap<String, usize>,
    functions: HashMap<String, String>,
    parent: Box<Option<Scope>>,
}

impl Scope {
    pub fn new(parent: Option<Self>) -> Self {
        Self {
            imports: Vec::new(),
            variables: HashMap::new(),
            functions: HashMap::new(),
            parent: Box::new(parent),
        }
    }

    pub fn insert_variable(&mut self, name: String, location: usize) {
        self.variables.insert(name, location);
    }

    pub fn get_variable(&self, name: &String) -> usize {
        match self.variables.get(name) {
            Some(loc) => *loc,
            None => match &*self.parent {
                Some(parent) => parent.get_variable(name),
                None => {
                    Error::panic(format!("Could not find variable {name} in this scope"));
                    unreachable!();
                }
            },
        }
    }

    pub fn add_import(&mut self, name: String) {
        self.imports.push(name);
    }

    pub fn get_imports(&self) -> Vec<String> {
        self.imports.clone()
    }

    pub fn import_contains(&self, name: &String) -> bool {
        let mut result = self.imports.contains(name);
        if !result {
            match &*self.parent {
                Some(parent) => result = parent.import_contains(name),
                None => (),
            };
        }
        result
    }

    pub fn variables_size(&self) -> usize {
        self.variables.len() * 8
    }

    pub fn add_function(&mut self, name: String, body: String) {
        self.functions.insert(name, body);
    }

    pub fn function_exists(&self, name: &String) -> bool {
        let mut result = self.functions.contains_key(name);
        if !result {
            match &*self.parent {
                Some(parent) => result = parent.function_exists(name),
                None => (),
            };
        }
        result
    }

    pub fn all_functions(&self) -> HashMap<String, String> {
        self.functions.clone()
    }
}

#[derive(Clone)]
pub struct CodeCtx {
    buffer: String,
    scope: Scope,
}

impl CodeCtx {
    pub fn new(parent: Option<Scope>) -> Self {
        Self {
            buffer: String::new(),
            scope: Scope::new(parent),
        }
    }

    pub fn from_parent(parent: Self) -> Self {
        let scope = parent.clone_scope();
        Self::new(Some(scope))
    }

    pub fn write_str<T: std::string::ToString>(&mut self, line: T) {
        self.buffer.push_str(&line.to_string());
    }

    pub fn mov<D: Display, S: Display>(&mut self, dest: D, src: S) {
        self.write_str(format!("  mov {dest}, {src}\n"));
    }

    pub fn push<S: Display>(&mut self, src: S) {
        self.write_str(format!("  push {src}\n"));
    }

    pub fn pop<D: Display>(&mut self, dest: D) {
        self.write_str(format!("  pop {dest}\n"));
    }

    pub fn insert_variable(&mut self, name: String, location: usize) {
        self.scope.insert_variable(name, location);
    }

    pub fn get_variable(&self, name: &String) -> usize {
        self.scope.get_variable(name)
    }

    pub fn add_import(&mut self, name: String) {
        self.scope.add_import(name);
    }

    pub fn get_imports(&self) -> Vec<String> {
        self.scope.get_imports()
    }

    pub fn import_contains(&self, name: &String) -> bool {
        self.scope.import_contains(name)
    }

    pub fn variables_size(&self) -> usize {
        self.scope.variables_size()
    }

    pub fn clear_variables(&mut self) {
        let len = self.variables_size() / 8;
        for _ in 0..len {
            self.write_str("  pop rcx\n");
        }
        self.write_str("  xor rcx, rcx\n");
    }

    pub fn add_function(&mut self, name: String, body: String) {
        self.scope.add_function(name, body);
    }

    pub fn function_exists(&self, name: &String) -> bool {
        self.scope.function_exists(name)
    }

    pub fn impl_functions(&mut self) {
        let functions = self.scope.all_functions();
        for (name, body) in functions.into_iter() {
            self.write_str(format!("{name}:\n"));
            self.write_str(body);
        }
    }

    pub fn clone_scope(&self) -> Scope {
        self.scope.clone()
    }

    pub fn get_buffer(self) -> String {
        self.buffer
    }
}
