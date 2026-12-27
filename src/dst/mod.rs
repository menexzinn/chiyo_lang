pub mod exit;
pub mod print;

use crate::frontend::Stmt;
pub fn handle_functions(name: &str, args: Vec<Stmt>) -> String {
    match name {
        "exit" => exit::exit(args),
        "printf" => print::print(args),
        _ => unimplemented!("Unexpected function {name}"),
    }
}
