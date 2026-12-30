use super::context::CodeCtx;
use crate::frontend::{BinaryOperator, FuncArg, Stmt, UnaryOperator};
use crate::utils::{error::Error, file::write_string_to_file};

use std::collections::HashMap;

type Stmts = Vec<Box<Stmt>>;

// TODO: remove const FILE_PATH
const FILE_PATH: &str = "main.asm";

const REGISTERS: [&'static str; 6] = ["rdi", "rsi", "rdx", "rcx", "r8", "r9"];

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
    ctx.push("rbp");
    ctx.mov("rbp", "rsp");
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

    fn generate_function_decl(
        &mut self,
        ctx: &mut CodeCtx,
        name: String,
        args: Vec<FuncArg>,
        body: Stmts,
    ) {
        let mut fn_body = CodeCtx::from_parent(ctx.clone());

        init_stack_frame(&mut fn_body);

        if args.len() > REGISTERS.len() {
            Error::panic("Max capacity for functions' arguments is 6 at the moment");
        }
        for i in 0..args.len() {
            let FuncArg {
                arg_name,
                arg_type: _,
            } = &args[i];
            self.global_stack_counter += 8;
            fn_body.insert_variable(arg_name.to_string(), self.global_stack_counter);
            fn_body.push(REGISTERS[i]);
        }

        for stmt in body {
            self.handle_stmt(&mut fn_body, *stmt);
        }
        fn_body.write_str("  xor rax, rax\n  leave\n  ret\n");

        self.global_stack_counter -= fn_body.variables_size();
        ctx.add_function(name, fn_body.get_buffer());
    }

    fn generate_while_loop(&mut self, ctx: &mut CodeCtx, cond: Stmt, body: Stmts) {
        let loop_name = format!("loop{}", self.jump_counter);
        self.jump_counter += 1;
        let next_section = format!("next{}", self.jump_counter);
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
                    Stmt::IntegerLiteral(value) => inner.mov("r10", value),
                    Stmt::FloatLiteral(value) => inner.mov("r10", value),
                    Stmt::BinaryExpression { operator, lhs, rhs } => {
                        self.generate_binary_expr(&mut inner, operator, *lhs, *rhs);
                        inner.pop("r10");
                    }
                    Stmt::Identifier(name) => {
                        let loc = inner.get_variable(&name);
                        inner.mov("r10", format!("[rbp - {loc}]"));
                    }
                    _ => unimplemented!(),
                };
                match *r {
                    Stmt::IntegerLiteral(value) => inner.write_str(format!("  cmp r10, {value}\n")),
                    Stmt::FloatLiteral(value) => inner.write_str(format!("  cmp r10, {value}\n")),
                    Stmt::BinaryExpression { operator, lhs, rhs } => {
                        self.generate_binary_expr(&mut inner, operator, *lhs, *rhs);
                        inner.pop("r11");
                        inner.write_str("  cmp r10, r11\n");
                    }
                    Stmt::Identifier(name) => {
                        let loc = inner.get_variable(&name);
                        inner.mov("r11", format!("[rbp - {loc}]"));
                        inner.write_str("  cmp r10, r11\n");
                    }
                    _ => unimplemented!(),
                };
                inner.write_str(format!("  {inv_op} {next_section}\n"));
            }
            Stmt::UnaryExpression { operator, rhs } => {
                self.generate_unary_expr(&mut inner, operator, *rhs);
                inner.pop("r10");
                inner.write_str("  cmp r10, 0\n");
                inner.write_str(format!("  jz {next_section}\n"));
            }
            Stmt::BooleanLiteral(value) => {
                self.match_expr_term(&mut inner, Stmt::BooleanLiteral(value));
                inner.pop("r10");
                inner.write_str("  cmp r10, 0\n");
                inner.write_str(format!("  jz {next_section}\n"));
            }
            Stmt::Identifier(name) => {
                let loc = inner.get_variable(&name);
                inner.mov("r10", format!("[rbp - {loc}]"));
                inner.write_str(format!("  cmp r10, 0\n  jz {next_section}\n"));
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
        let name1 = format!("_start{}", self.jump_counter);
        self.jump_counter += 1;
        let name2 = format!("_start{}", self.jump_counter);
        self.jump_counter += 1;

        let mut inner = CodeCtx::from_parent(ctx.clone());
        match cond {
            Stmt::BinaryExpression { operator, lhs, rhs } => {
                let inv_op = operator_asm_jump_name(operator.inverse());
                self.match_expr_term(&mut inner, *lhs);
                self.match_expr_term(&mut inner, *rhs);

                inner.pop("r11");
                inner.pop("r10");
                inner.write_str("  cmp r10, r11\n");
                inner.write_str(format!("  {inv_op} {name1}\n"));
            }
            Stmt::UnaryExpression { operator, rhs } => {
                self.generate_unary_expr(&mut inner, operator, *rhs);
                inner.pop("r10");
                inner.write_str("  cmp r10, 0\n");
                inner.write_str(format!("  jz {name1}\n"));
            }
            Stmt::BooleanLiteral(value) => {
                self.match_expr_term(&mut inner, Stmt::BooleanLiteral(value));
                inner.pop("r10");
                inner.write_str("  cmp rdi, 0\n");
                inner.write_str(format!("  jz {name1}\n"));
            }
            Stmt::Identifier(name) => {
                let loc = inner.get_variable(&name);
                inner.mov("r10", format!("[rbp - {loc}]"));
                inner.write_str("  cmp r10, 0\n");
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
            Stmt::IntegerLiteral(value) => ctx.mov("rax", value),
            Stmt::FloatLiteral(value) => ctx.mov("rax", value),
            Stmt::BooleanLiteral(value) => match value {
                true => ctx.mov("rax", 1),
                false => ctx.mov("rax", 0),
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
                ctx.mov("rax", format!("[rbp - {loc}]"));
            }
            _ => unimplemented!(),
        };
        ctx.push("rax");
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

        // TODO: optimize this
        ctx.pop("r11"); // second value (top of stack)
        ctx.pop("r10"); // first value (bottom of stack)
        ctx.write_str(format!("  {op} r10, r11\n")); // operate
        ctx.push("r10"); // push value to stack
    }

    fn generate_unary_expr(&mut self, ctx: &mut CodeCtx, operator: UnaryOperator, rhs: Stmt) {
        self.match_expr_term(ctx, rhs);
        ctx.pop("rax");
        match operator {
            UnaryOperator::LogicalNegation => {
                // "not rdi" doesn't work because ~number = -number - 1
                // xor 0, 1 = 1     xor 1, 1 = 0
                ctx.write_str("  xor rax, 1\n");
            }
            UnaryOperator::MathematicalNegative => {
                ctx.write_str("  neg rax\n");
            }
        }
        ctx.push("rax");
    }

    fn generate_function_call(&mut self, ctx: &mut CodeCtx, name: String, args: Vec<Box<Stmt>>) {
        if args.len() > REGISTERS.len() {
            Error::panic("Max of 6 arguments per function");
        }

        if !ctx.function_exists(&name) && !ctx.import_contains(&name) {
            Error::panic("Function does not exist or was not imported")
        }

        for i in 0..args.len() {
            match &*args[i] {
                Stmt::BinaryExpression { .. } | Stmt::UnaryExpression { .. } => {
                    self.handle_stmt(ctx, *args[i].clone());
                    ctx.pop("rax");
                }
                Stmt::StringLiteral(value) => {
                    let name = format!("str_{}", self.strings.len());
                    self.insert_string(name.clone(), value.into());
                    ctx.write_str(format!("  mov rax, {name}\n"));
                    ctx.mov("rax", name);
                }
                _ => self.handle_stmt(ctx, *args[i].clone()),
            };
            ctx.mov(REGISTERS[i], "rax");
        }
        ctx.write_str(format!("  xor rax, rax\n  call {name}\n"));
    }

    fn handle_stmt(&mut self, ctx: &mut CodeCtx, stmt: Stmt) {
        match stmt {
            Stmt::IntegerLiteral(value) => ctx.mov("rax", value),
            Stmt::FloatLiteral(value) => ctx.mov("rax", value),
            Stmt::BooleanLiteral(value) => match value {
                true => ctx.mov("rax", 1),
                false => ctx.mov("rax", 0),
            },
            Stmt::StringLiteral(_) => todo!(),
            Stmt::Identifier(name) => {
                let loc = ctx.get_variable(&name);
                ctx.mov("rax", format!("[rbp - {loc}]"));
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
                    ctx.push("rax");
                }
            },
            Stmt::VariableAssignment { name, value } => {
                let loc = ctx.get_variable(&name);
                self.handle_stmt(ctx, *value);
                ctx.pop(format!("[rbp - {loc}]"));
            }
            Stmt::ConditionalExpression {
                condition,
                body,
                elseb,
            } => self.generate_conditional_expr(ctx, *condition, body, elseb),
            Stmt::WhileLoop { condition, body } => self.generate_while_loop(ctx, *condition, body),
            Stmt::FunctionDeclaration {
                name,
                args,
                return_type: _,
                body,
            } => {
                self.generate_function_decl(ctx, name, args, body);
            }
            Stmt::FunctionCall { name, args } => self.generate_function_call(ctx, name, args),
            Stmt::Return(value) => {
                self.handle_stmt(ctx, *value.clone());
                match *value {
                    Stmt::BinaryExpression { .. } | Stmt::UnaryExpression { .. } => ctx.pop("rax"),
                    _ => (),
                };
                ctx.write_str("  leave\n  ret\n");
            }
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

        ctx.write_str("section .text\nglobal main\n");
        global.impl_functions();
        ctx.write_str(global.get_buffer());

        // variables' section baby
        ctx.write_str("section .data\n");
        for (key, value) in self.strings.clone().into_iter() {
            ctx.write_str(format!("  {key} db \'{value}\', 0x0a\n"));
        }

        write_string_to_file(FILE_PATH, ctx.get_buffer());
    }
}
