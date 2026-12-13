use crate::utils::error::Error;

use std::collections::HashMap;

#[derive(Clone)]
pub struct Scope {
    imports: Vec<String>,
    variables: HashMap<String, usize>,
    parent: Box<Option<Scope>>,
}

impl Scope {
    pub fn new(p: Option<Self>) -> Self {
        Self {
            imports: Vec::new(),
            variables: HashMap::new(),
            parent: Box::new(p),
        }
    }

    pub fn insert_variable(&mut self, name: String, location: usize) {
        self.variables.insert(name, location);
    }

    pub fn get_variable(&self, name: &String) -> usize {
        match self.variables.get(name) {
            Some(loc) => *loc,
            _ => match &*self.parent {
                Some(scope) => scope.get_variable(name),
                _ => {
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

    pub fn variables_size(&self) -> usize {
        self.variables.len() * 8
    }
}

#[derive(Clone)]
pub struct CodeCtx {
    buffer: String,
    scope: Scope,
}

impl CodeCtx {
    pub fn new(p: Option<Scope>) -> Self {
        Self {
            buffer: String::new(),
            scope: Scope::new(p),
        }
    }

    pub fn from_parent(parent: Self) -> Self {
        let scope = parent.clone_scope();
        Self::new(Some(scope))
    }

    pub fn write_str<S: std::string::ToString>(&mut self, line: S) {
        self.buffer.push_str(&line.to_string());
    }

    pub fn generate_number<N: std::fmt::Display>(&mut self, number: N) {
        self.write_str(format!("  push {number}\n"));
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

    pub fn clone_scope(&self) -> Scope {
        self.scope.clone()
    }

    pub fn get_buffer(self) -> String {
        self.buffer
    }
}
