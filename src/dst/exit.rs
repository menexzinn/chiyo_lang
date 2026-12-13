use crate::frontend::Stmt;

// TODO: accept evaluated binary expressions
pub fn exit(args: Vec<Stmt>) -> String {
    let mut result: String = String::new();
    if args.len() != 1 {
        return result;
    }

    match &args[0] {
        Stmt::IntegerLiteral(value) => {
            result.push_str("  mov rsp, rbp\n");
            result.push_str("  pop rbp\n");
            result.push_str(&format!("  mov rax, {value}\n"));
            result.push_str("  ret\n");
        }
        Stmt::FloatLiteral(value) => {
            let loc = *value as i32;
            result.push_str(&format!("  mov rax, [rbp - {loc}]\n"));
            result.push_str("  mov rsp, rbp\n");
            result.push_str("  pop rbp\n");
            result.push_str("  ret\n");
        }
        _ => panic!("CODEGEN: Value for exit must have type int"),
    };
    result
}
