use crate::frontend::Stmt;

pub fn print(args: Vec<Stmt>) -> String {
    let mut result: String = String::new();
    if args.len() < 1 {
        return result;
    }

    // you print variables, not pure strings
    let variable = match &args[0] {
        Stmt::Identifier(value) => value,
        _ => unimplemented!(),
    };

    result.push_str(&format!("  mov rdi, str_{variable}\n"));
    if args.len() == 2 {
        match &args[1] {
            Stmt::IntegerLiteral(value) => result.push_str(&format!("  mov rsi, {value}\n")),
            Stmt::FloatLiteral(loc) => result.push_str(&format!("  mov rsi, [rbp - {loc}]\n")),
            _ => unreachable!(),
        }
    }
    result.push_str("  xor rax, rax\n");
    result.push_str("  call printf\n");
    result
}
