use crate::enums::{
    Type,
    Statement,
    ImportItem,
    Expression,
    PropertyAccessor,
};

#[derive(Debug, Clone)]
pub struct Parameter {
    pub name: String,
    pub param_type: Type,
}

#[derive(Debug, Clone)]
pub struct FunctionDefinition {
    pub is_exported: bool,
    pub name: String,
    pub return_type: Type,
    pub parameters: Vec<Parameter>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct ImportStatement {
    pub path: Vec<String>,
    pub items: ImportItem,
}

#[derive(Debug, Clone)]
pub struct GlobalVariable {
    pub is_exported: bool,
    pub name: String,
    pub var_type: Option<Type>,
    pub value: Expression,
}

#[derive(Debug, Clone)]
pub struct StructDefinition {
    pub is_exported: bool,
    pub name: String,
    pub type_parameters: Vec<String>,
    pub data_members: Vec<DataMember>,
    pub methods: Vec<StructMethod>,
    pub operators: Vec<OperatorOverload>,
    pub converters: Vec<ConverterDefinition>,
}

#[derive(Debug, Clone)]
pub struct DataMember {
    pub name: String,
    pub member_type: Type,
    pub default_value: Option<Expression>,
    pub accessors: Vec<PropertyAccessor>,
}

#[derive(Debug, Clone)]
pub struct StructMethod {
    pub is_exported: bool,
    pub is_default_constructor: bool,
    pub name: String,
    pub return_type: Type,
    pub parameters: Vec<Parameter>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct OperatorOverload {
    pub is_exported: bool,
    pub operator: String,
    pub parameter: Parameter,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct ConverterDefinition {
    pub is_exported: bool,
    pub target_type: Type,
    pub body: Vec<Statement>,
}