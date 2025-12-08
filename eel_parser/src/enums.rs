#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int8,
    Int16,
    Int32,
    Int64,
    Int128,
    Uint8,
    Uint16,
    Uint32,
    Uint64,
    Uint128,
    Float32,
    Float64,
    Char,
    String,
    Bool,
    Array(Box<Type>),
    Custom(String),
    Void,
}

#[derive(Debug, Clone)]
pub enum Expression {
    IntLiteral(i128),
    FloatLiteral(f64),
    CharLiteral(char),
    StringLiteral(String),
    BoolLiteral(bool),
    Identifier(String),
    This,
    MemberAccess {
        object: Box<Expression>,
        member: String,
    },
    ArrayLiteral(Vec<Expression>),
    ArrayAllocation(Box<Expression>),
    ArrayIndex {
        array: Box<Expression>,
        index: Box<Expression>,
    },
    FunctionCall {
        name: String,
        arguments: Vec<Expression>,
    },
    MethodCall {
        object: Box<Expression>,
        method: String,
        arguments: Vec<Expression>,
    },
    TypeCast {
        target_type: Type,
        value: Box<Expression>,
    },
    FormattedString(Vec<FormatPart>),
    Binary {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
    },
    Unary {
        operator: UnaryOperator,
        operand: Box<Expression>,
    },
}

#[derive(Debug, Clone)]
pub enum Statement {
    Return(Expression),
    VariableDeclaration {
        name: String,
        var_type: Option<Type>,
        value: Expression,
    },
    Assignment {
        name: String,
        value: Expression,
    },
    MemberAssignment {
        object: Expression,
        member: String,
        value: Expression,
    },
    ArrayAssignment {
        array: Expression,
        index: Expression,
        value: Expression,
    },
    CompoundAssignment {
        target: String,
        operator: CompoundOperator,
        value: Expression,
    },
    Increment {
        target: Expression,
    },
    Decrement {
        target: Expression,
    },
    If {
        condition: Expression,
        then_block: Vec<Statement>,
        elif_branches: Vec<(Expression, Vec<Statement>)>,
        else_block: Option<Vec<Statement>>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    For {
        init: Box<Statement>,
        condition: Expression,
        increment: Box<Statement>,
        body: Vec<Statement>,
    },
    ForIn {
        variable: String,
        var_type: Option<Type>,
        iterable: Expression,
        body: Vec<Statement>,
    },
    DoWhile {
        body: Vec<Statement>,
        condition: Expression,
    },
    Loop {
        body: Vec<Statement>,
    },
    Break,
    Continue,
    Expression(Expression),
}

#[derive(Debug, Clone)]
pub enum ImportItem {
    Specific(Vec<String>),
    Wildcard,
    Single(String),
}

#[derive(Debug, Clone)]
pub enum FormatPart {
    Literal(String),
    Expression(Box<Expression>),
}

#[derive(Debug, Clone)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Potentiate,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    And,
    Or,
}

#[derive(Debug, Clone)]
pub enum UnaryOperator {
    Negate,
    Not,
}

#[derive(Debug, Clone)]
pub enum CompoundOperator {
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    ModAssign,
}

#[derive(Debug, Clone)]
pub enum PropertyAccessor {
    Get,
    Set,
    Const,
    Static,
}