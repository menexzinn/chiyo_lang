use super::context::CodeCtx;
use crate::dst::handle_functions;
use crate::frontend::{BinaryOperator, Stmt, UnaryOperator};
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
        }
    }

    fn insert_string(&mut self, key: String, value: String) {
        self.strings.insert(key, value);
    }

    fn get_string(&self, key: &String) -> Option<&String> {
        self.strings.get(key)
    }

    fn generate_while_loop(&mut self, ctx: &mut CodeCtx, cond: Stmt, body: Stmts) {
        let loop_name = format!("start{}", self.jump_counter);
        self.jump_counter += 1;
        let next_section = format!("start{}", self.jump_counter);
        self.jump_counter += 1;

        let mut inner = CodeCtx::from_parent(ctx.clone());
        inner.write_str(format!("  jmp {loop_name}\n{loop_name}:\n"));

        match cond {
            Stmt::BinaryExpression {
                operator: op,
                lhs: l,
                rhs: r,
            } => {
                let inv_op = operator_asm_jump_name(op.inverse());
                match *l {
                    Stmt::IntegerLiteral(value) => inner.write_str(format!("  mov rdi, {value}\n")),
                    Stmt::FloatLiteral(value) => inner.write_str(format!("  mov rdi, {value}\n")),
                    Stmt::BinaryExpression { operator, lhs, rhs } => {
                        self.generate_binary_expr(&mut inner, operator, *lhs, *rhs);
                        inner.write_str("  pop rdi\n");
                    }
                    Stmt::Identifier(name) => {
                        let loc = inner.get_variable(&name);
                        inner.write_str(format!("  mov rdi, [rbp - {loc}]\n"));
                    }
                    _ => unimplemented!(),
                };
                match *r {
                    Stmt::IntegerLiteral(value) => inner.write_str(format!("  cmp rdi, {value}\n")),
                    Stmt::FloatLiteral(value) => inner.write_str(format!("  cmp rdi, {value}\n")),
                    Stmt::BinaryExpression { operator, lhs, rhs } => {
                        self.generate_binary_expr(&mut inner, operator, *lhs, *rhs);
                        inner.write_str("  pop rsi\n  cmp rdi, rsi\n");
                    }
                    Stmt::Identifier(name) => {
                        let loc = inner.get_variable(&name);
                        inner.write_str(format!("  mov rsi, [rbp - {loc}]\n"));
                        inner.write_str("  cmp rdi, rsi\n");
                    }
                    _ => unimplemented!(),
                };
                inner.write_str(format!("  {inv_op} {next_section}\n"));
            }
            Stmt::UnaryExpression { operator, rhs } => {
                self.generate_unary_expr(&mut inner, operator, *rhs);
                inner.write_str("  pop rdi\n  cmp rdi, 0\n");
                inner.write_str(format!("  jz {next_section}\n"));
            }
            Stmt::BooleanLiteral(value) => {
                self.match_expr_term(&mut inner, Stmt::BooleanLiteral(value));
                inner.write_str("  pop rdi\n  cmp rdi, 0\n");
                inner.write_str(format!("  jz {next_section}\n"));
            }
            Stmt::Identifier(name) => {
                let loc = inner.get_variable(&name);
                inner.write_str(format!("  mov rdi, [rbp - {loc}]\n"));
                inner.write_str(format!("  cmp rdi, 0\n  jz {next_section}\n"));
            }
            _ => Error::panic("Unexpected definition for condition"),
        }

        for stmt in body {
            self.handle_stmt(&mut inner, *stmt);
        }

        self.global_stack_counter -= inner.variables_size();
        inner.clear_variables();
        ctx.write_str(inner.get_buffer());

        ctx.write_str(format!("  jmp {loop_name}\n"));
        ctx.write_str(format!("{next_section}:\n"));
    }

    fn generate_conditional_expr(
        &mut self,
        ctx: &mut CodeCtx,
        cond: Stmt,
        body: Stmts,
        elseb: Stmts,
    ) {
        let name1 = format!("start{}", self.jump_counter);
        self.jump_counter += 1;
        let name2 = format!("start{}", self.jump_counter);
        self.jump_counter += 1;

        let mut inner = CodeCtx::from_parent(ctx.clone());
        match cond {
            Stmt::BinaryExpression { operator, lhs, rhs } => {
                let inv_op = operator_asm_jump_name(operator.inverse());
                self.match_expr_term(&mut inner, *lhs);
                self.match_expr_term(&mut inner, *rhs);

                inner.write_str("  pop rsi\n  pop rdi\n  cmp rdi, rsi\n");
                inner.write_str(format!("  {inv_op} {name1}\n"));
            }
            Stmt::UnaryExpression { operator, rhs } => {
                self.generate_unary_expr(&mut inner, operator, *rhs);
                inner.write_str("  pop rdi\n  cmp rdi, 0\n");
                inner.write_str(format!("  jz {name1}\n"));
            }
            Stmt::BooleanLiteral(value) => {
                self.match_expr_term(&mut inner, Stmt::BooleanLiteral(value));
                inner.write_str("  pop rdi\n  cmp rdi, 0\n");
                inner.write_str(format!("  jz {name1}\n"));
            }
            Stmt::Identifier(name) => {
                let loc = inner.get_variable(&name);
                inner.write_str(format!("  mov rdi, [rbp - {loc}]\n"));
                inner.write_str("  cmp rdi, 0\n");
                inner.write_str(format!("  jz {name1}\n"));
            }
            _ => Error::panic("Unexpected definition for condition"),
        };

        for stmt in body {
            self.handle_stmt(&mut inner, *stmt);
        }

        self.global_stack_counter -= inner.variables_size();
        inner.clear_variables();
        ctx.write_str(inner.get_buffer());

        ctx.write_str(format!("  jmp {name2}\n"));

        let mut else_ctx = CodeCtx::from_parent(ctx.clone());
        else_ctx.write_str(format!("{name1}:\n"));
        for stmt in elseb {
            self.handle_stmt(&mut else_ctx, *stmt);
        }
        else_ctx.write_str(format!("  jmp {name2}\n"));
        else_ctx.write_str(format!("{name2}:\n"));

        self.global_stack_counter -= else_ctx.variables_size();
        else_ctx.clear_variables();
        ctx.write_str(else_ctx.get_buffer());
    }

    fn match_expr_term(&mut self, ctx: &mut CodeCtx, stmt: Stmt) {
        match stmt {
            Stmt::IntegerLiteral(value) => ctx.generate_number(value),
            Stmt::FloatLiteral(value) => ctx.generate_number(value),
            Stmt::BooleanLiteral(value) => match value {
                true => ctx.generate_number(1),
                false => ctx.generate_number(0),
            },
            Stmt::BinaryExpression {
                operator: o,
                lhs: l,
                rhs: r,
            } => self.generate_binary_expr(ctx, o, *l, *r),
            Stmt::UnaryExpression {
                operator: o,
                rhs: r,
            } => self.generate_unary_expr(ctx, o, *r),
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
        self.match_expr_term(ctx, lhs);
        self.match_expr_term(ctx, rhs);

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

    fn generate_unary_expr(&mut self, ctx: &mut CodeCtx, operator: UnaryOperator, rhs: Stmt) {
        self.match_expr_term(ctx, rhs);
        ctx.write_str("  pop rdi\n");
        match operator {
            UnaryOperator::LogicalNegation => {
                // "not rdi" doesn't work because ~number = -number - 1
                // xor 0, 1 = 1     xor 1, 1 = 0
                ctx.write_str("  xor rdi, 1\n");
            }
            UnaryOperator::MathematicalNegative => {
                ctx.write_str("  neg rdi\n");
            }
        }
        ctx.write_str("  push rdi\n");
    }

    fn generate_function_call(&mut self, ctx: &mut CodeCtx, name: String, args: Vec<Box<Stmt>>) {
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

        ctx.write_str(handle_functions(&name, args));
    }

    fn handle_stmt(&mut self, ctx: &mut CodeCtx, stmt: Stmt) {
        match stmt {
            Stmt::IntegerLiteral(value) => ctx.generate_number(value),
            Stmt::FloatLiteral(value) => ctx.generate_number(value),
            Stmt::BooleanLiteral(value) => match value {
                true => ctx.generate_number(1),
                false => ctx.generate_number(0),
            },
            Stmt::StringLiteral(_) => todo!(),
            Stmt::Identifier(name) => {
                let loc = ctx.get_variable(&name);
                ctx.write_str(format!("  mov rdi, [rbp - {loc}]\n"));
            }
            Stmt::Import(name) => ctx.add_import(name.clone()),
            Stmt::BinaryExpression { operator, lhs, rhs } => {
                self.generate_binary_expr(ctx, operator, *lhs, *rhs);
            }
            Stmt::UnaryExpression { operator, rhs } => {
                self.generate_unary_expr(ctx, operator, *rhs);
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
            Stmt::FunctionCall { name, args } => self.generate_function_call(ctx, name, args),
            _ => unimplemented!(),
        };
    }

    pub fn generate_code(&mut self, program: Stmt) {
        let Stmt::Program { body } = program else {
            unreachable!()
        };

        let mut ctx = CodeCtx::new(None);

        let mut global = CodeCtx::new(None);
        let _: () = body
            .into_iter()
            .map(|stmt| self.handle_stmt(&mut global, *stmt))
            .collect();

        for import in global.get_imports() {
            ctx.write_str(format!("extern {import}\n"));
        }

        ctx.write_str("section .text\n");
        ctx.write_str("global main\n");
        ctx.write_str("main:\n");

        init_stack_frame(&mut ctx);
        ctx.write_str(global.get_buffer());

        // variables' section baby
        ctx.write_str("section .data\n");

        for (key, value) in self.strings.clone().into_iter() {
            ctx.write_str(format!("  str_{key} db \'{value}\', 0x0a\n"));
        }

        write_string_to_file(FILE_PATH, ctx.get_buffer());
    }
}
