#[derive(Clone, Copy, Debug)]
pub enum UnaryOperator {
    MathematicalNegative,
    LogicalNegation,
}

#[derive(Clone, Copy, Debug)]
pub enum BinaryOperator {
    // arithmetic
    Add,
    Subtract,
    Multiply,
    Divide,

    // comparative
    Equals,
    NotEqual,
    GreaterEqual,
    LessEqual,
    Greater,
    Less,
    And,
    Or,
}

impl BinaryOperator {
    pub fn inverse(&self) -> Self {
        match self {
            Self::Equals => Self::NotEqual,
            Self::NotEqual => Self::Equals,
            Self::GreaterEqual => Self::Less,
            Self::LessEqual => Self::Greater,
            Self::Greater => Self::LessEqual,
            Self::Less => Self::GreaterEqual,
            _ => unimplemented!(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct FuncArg {
    pub arg_name: String,
    pub arg_type: String,
}

#[derive(Clone, Debug)]
pub enum Stmt {
    Program {
        body: Vec<Box<Stmt>>,
    },

    StringLiteral(String),
    IntegerLiteral(i32),
    FloatLiteral(f32),
    BooleanLiteral(bool),
    Identifier(String),
    NilLiteral,

    UnaryExpression {
        operator: UnaryOperator,
        rhs: Box<Stmt>,
    },

    BinaryExpression {
        operator: BinaryOperator,
        lhs: Box<Stmt>,
        rhs: Box<Stmt>,
    },

    ConditionalExpression {
        condition: Box<Stmt>,
        body: Vec<Box<Stmt>>,
        elseb: Vec<Box<Stmt>>,
    },

    WhileLoop {
        condition: Box<Stmt>,
        body: Vec<Box<Stmt>>,
    },

    VariableDeclaration {
        name: String,
        var_type: String,
        value: Box<Stmt>,
    },

    VariableAssignment {
        name: String,
        value: Box<Stmt>,
    },

    FunctionDeclaration {
        name: String,
        return_type: Option<String>,
        args: Vec<FuncArg>,
        body: Vec<Box<Stmt>>,
    },

    FunctionCall {
        name: String,
        args: Vec<Box<Stmt>>,
    },

    Return(Box<Stmt>),

    Import(String),
}
