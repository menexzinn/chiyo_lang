use super::context::CodeCtx;
use crate::dst::*;
use crate::frontend::{BinaryOperator, Stmt};
use crate::utils::{error::Error, file::write_string_to_file};

use std::collections::HashMap;

type Stmts = Vec<Box<Stmt>>;

const FILE_PATH: &str = "main.asm";

// GOOD PRACTICES I SHOULD FOLLOW SOMEDAY (just for C)
// 1. RAX for math and return of functions
// 2. RCX for counter
fn operator_asm_jump_name(op: BinaryOperator) -> &'static str {
    match op {
        BinaryOperator::Equals => "je",
        BinaryOperator::NotEqual => "jne",
        BinaryOperator::Greater => "jg",
        BinaryOperator::GreaterEqual => "jge",
        BinaryOperator::Less => "jl",
        BinaryOperator::LessEqual => "jle",
        BinaryOperator::And => todo!(),
        BinaryOperator::Or => todo!(),
        _ => {
            Error::panic("Unexpected operation for condition");
            unreachable!();
        }
    }
}

fn init_stack_frame(ctx: &mut CodeCtx) {
    ctx.write_str("  push rbp\n");
    ctx.write_str("  mov rbp, rsp\n");
}

fn restore_stack_frame(ctx: &mut CodeCtx) {
    ctx.write_str("  mov rsp, rbp\n");
    ctx.write_str("  pop rbp\n");
}

pub struct Generator {
    global_stack_counter: usize,
    jump_counter: usize,

    strings: HashMap<String, String>,
}

// TODO: local variable strings
impl Generator {
    pub fn new() -> Self {
        Self {
            global_stack_counter: 0,
            jump_counter: 0,

            strings: HashMap::new(),
            // ctx.scope: Scope::new(None),
        }
    }

    fn insert_string(&mut self, key: String, value: String) {
        self.strings.insert(key, value);
    }

    fn get_string(&self, key: &String) -> Option<&String> {
        self.strings.get(key)
    }

    // TODO: accept unary expressions and single booleans
    fn generate_while_loop(&mut self, ctx: &mut CodeCtx, cond: Stmt, body: Stmts) {
        let Stmt::BinaryExpression { operator, lhs, rhs } = cond else {
            Error::panic("Unexpected definition for condition");
            unreachable!();
        };

        let inv_op = operator_asm_jump_name(operator.inverse());

        let left = match *lhs {
            Stmt::IntegerLiteral(value) => format!("  mov rdi, {value}\n"),
            Stmt::FloatLiteral(value) => format!("  mov rdi, {value}\n"),
            Stmt::BinaryExpression {
                operator,
                lhs: l,
                rhs: r,
            } => {
                self.generate_binary_expr(ctx, operator, *l, *r);
                "  pop rdi\n".to_string()
            }
            Stmt::Identifier(name) => {
                format!("  mov rdi, [rbp - {}]\n", ctx.get_variable(&name))
            }
            _ => unimplemented!(),
        };
        let right = match *rhs {
            Stmt::IntegerLiteral(value) => format!("  cmp rdi, {value}\n"),
            Stmt::FloatLiteral(value) => format!("  cmp rdi, {value}\n"),
            Stmt::Identifier(name) => {
                format!("  cmp rdi, [rbp - {}]\n", ctx.get_variable(&name))
            }
            Stmt::BinaryExpression { operator, lhs, rhs } => {
                self.generate_binary_expr(ctx, operator, *lhs, *rhs);
                "  pop rsi\n  cmp rdi, rsi\n".to_string()
            }
            _ => unimplemented!(),
        };

        let loop_name = format!("start{}", self.jump_counter);
        self.jump_counter += 1;
        let next_section = format!("start{}", self.jump_counter);
        self.jump_counter += 1;

        let mut inner = CodeCtx::from_parent(ctx.clone());
        inner.write_str(format!("  jmp {loop_name}\n"));
        inner.write_str(format!("{loop_name}:\n"));
        inner.write_str(&left);
        inner.write_str(&right);
        inner.write_str(format!("  {inv_op} {next_section}\n"));
        for stmt in body {
            self.handle_stmt(&mut inner, *stmt);
        }

        let allocated = inner.variables_size();
        self.global_stack_counter -= allocated;

        inner.clear_variables();
        ctx.write_str(inner.get_buffer());
        ctx.write_str(format!("  jmp {loop_name}\n"));
        ctx.write_str(format!("{next_section}:\n"));
    }

    // TODO: accept unary expressions and single booleans
    fn generate_conditional_expr(
        &mut self,
        ctx: &mut CodeCtx,
        cond: Stmt,
        body: Stmts,
        elseb: Stmts,
    ) {
        let Stmt::BinaryExpression { operator, lhs, rhs } = cond else {
            Error::panic("Unexpected definition for condition");
            unreachable!()
        };

        let inv_op = operator_asm_jump_name(operator.inverse());
        self.match_binary_expr_term(ctx, *lhs);
        self.match_binary_expr_term(ctx, *rhs);

        let mut inner = CodeCtx::from_parent(ctx.clone());
        inner.write_str("  pop rsi\n");
        inner.write_str("  pop rdi\n");
        inner.write_str("  cmp rdi, rsi\n");

        let name1 = format!("start{}", self.jump_counter);
        self.jump_counter += 1;
        let name2 = format!("start{}", self.jump_counter);
        self.jump_counter += 1;

        inner.write_str(format!("  {inv_op} {name1}\n"));
        for stmt in body {
            self.handle_stmt(&mut inner, *stmt);
        }

        let allocated = inner.variables_size();
        self.global_stack_counter -= allocated;

        inner.clear_variables();
        ctx.write_str(inner.get_buffer());
        ctx.write_str(format!("  jmp {name2}\n"));

        ctx.write_str(format!("{name1}:\n"));
        for stmt in elseb {
            self.handle_stmt(ctx, *stmt);
        }
        ctx.write_str(format!("  jmp {name2}\n"));
        ctx.write_str(format!("{name2}:\n"));
    }

    fn match_binary_expr_term(&mut self, ctx: &mut CodeCtx, stmt: Stmt) {
        match stmt {
            Stmt::IntegerLiteral(value) => ctx.generate_number(value),
            Stmt::FloatLiteral(value) => ctx.generate_number(value),
            Stmt::BinaryExpression {
                operator: ino,
                lhs: inl,
                rhs: inr,
            } => self.generate_binary_expr(ctx, ino, *inl, *inr),
            Stmt::Identifier(name) => {
                let loc = ctx.get_variable(&name);
                ctx.write_str(format!("  push [rbp - {loc}]\n"));
            }
            _ => unimplemented!(),
        };
    }

    fn generate_binary_expr(
        &mut self,
        ctx: &mut CodeCtx,
        operator: BinaryOperator,
        lhs: Stmt,
        rhs: Stmt,
    ) {
        self.match_binary_expr_term(ctx, lhs);
        self.match_binary_expr_term(ctx, rhs);

        let op = match operator {
            BinaryOperator::Add => "add",
            BinaryOperator::Subtract => "sub",
            BinaryOperator::Multiply => "mul",
            BinaryOperator::Divide => "div",
            _ => unimplemented!(),
        };

        ctx.write_str("  pop rsi\n"); // second value (top of stack)
        ctx.write_str("  pop rdi\n"); // first value (bottom of stack)
        ctx.write_str(format!("  {op} rdi, rsi\n")); // operate
        ctx.write_str("  push rdi\n"); // push value to stack
    }

    fn generate_function_call(
        &mut self,
        ctx: &mut CodeCtx,
        name: String,
        args: Vec<Box<Stmt>>,
        is_dst: bool,
    ) {
        if !is_dst {
            unimplemented!("For now you can use only library functions!")
        }

        let args: Vec<Stmt> = args
            .into_iter()
            .map(|stmt| match *stmt {
                Stmt::Identifier(name) => match self.get_string(&name) {
                    Some(_) => Stmt::Identifier(name),
                    _ => {
                        let loc = ctx.get_variable(&name);
                        Stmt::FloatLiteral(loc as f32)
                    }
                },
                Stmt::StringLiteral(value) => {
                    let name = format!("{}", self.strings.len());
                    self.insert_string(name.clone(), value);
                    Stmt::Identifier(name)
                }
                _ => *stmt,
            })
            .collect();
        let to_append = match name.as_str() {
            "exit" => exit(args),
            "print" => print(args),
            _ => unimplemented!(),
        };

        for line in to_append {
            ctx.write_str(line);
        }
    }

    fn handle_stmt(&mut self, ctx: &mut CodeCtx, stmt: Stmt) {
        match stmt {
            Stmt::IntegerLiteral(value) => ctx.generate_number(value),
            Stmt::FloatLiteral(value) => ctx.generate_number(value),
            Stmt::StringLiteral(_) => todo!(),
            Stmt::Identifier(name) => {
                let loc = ctx.get_variable(&name);
                ctx.write_str(format!("  mov rdi, [rbp - {loc}]\n"));
            }
            Stmt::BinaryExpression { operator, lhs, rhs } => {
                self.generate_binary_expr(ctx, operator, *lhs, *rhs);
            }
            Stmt::VariableDeclaration {
                name,
                var_type: _,
                value,
            } => match *value {
                Stmt::StringLiteral(value) => {
                    self.insert_string(name, value);
                }
                _ => {
                    self.global_stack_counter += 8;
                    ctx.insert_variable(name, self.global_stack_counter);
                    self.handle_stmt(ctx, *value);
                }
            },
            Stmt::VariableAssignment { name, value } => {
                let loc = ctx.get_variable(&name);
                self.handle_stmt(ctx, *value);
                ctx.write_str(format!("  pop [rbp - {loc}]\n"));
            }
            Stmt::ConditionalExpression {
                condition,
                body,
                elseb,
            } => self.generate_conditional_expr(ctx, *condition, body, elseb),
            Stmt::WhileLoop { condition, body } => self.generate_while_loop(ctx, *condition, body),
            Stmt::FunctionDeclaration {
                name: _,
                return_type: _,
                args: _,
                body: _,
            } => unimplemented!(),
            Stmt::FunctionCall { name, args, is_dst } => {
                self.generate_function_call(ctx, name, args, is_dst)
            }
            _ => unimplemented!(),
        };
    }

    pub fn generate_code(&mut self, program: Stmt) {
        let Stmt::Program { body } = program else {
            unreachable!()
        };

        let mut ctx = CodeCtx::new(None);

        ctx.write_str("extern exit\n");
        ctx.write_str("extern print\n");

        ctx.write_str("section .text\n");
        ctx.write_str("global _start\n");
        ctx.write_str("_start:\n");

        let mut global = CodeCtx::new(None);
        let _: () = body
            .into_iter()
            .map(|stmt| self.handle_stmt(&mut global, *stmt))
            .collect();

        init_stack_frame(&mut ctx);
        ctx.write_str(global.get_buffer());
        restore_stack_frame(&mut ctx);

        ctx.write_str("  mov rax, 60\n");
        ctx.write_str("  mov rdi, 0\n");
        ctx.write_str("  syscall\n");

        // variables' section baby
        ctx.write_str("section .data\n");

        for (key, value) in self.strings.clone().into_iter() {
            ctx.write_str(format!("  str_{key} db \'{value}\', 0x0a\n"));
            ctx.write_str(format!("  str_{key}Len equ $ - str_{key}\n"));
        }

        write_string_to_file(FILE_PATH, ctx.get_buffer());
    }
}
