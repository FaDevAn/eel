use eel_lexer::token::Token;
use eel_lexer::token_type::TokenType;
use eel_lexer::lexer::Lexer;

use crate::enums::{
    Expression,
    ImportItem,
    PropertyAccessor,
    Statement,
    Type,
    CompoundOperator,
    BinaryOperator,
    UnaryOperator,
    FormatPart,
};

use crate::structs::{
    FunctionDefinition,
    ImportStatement,
    GlobalVariable,
    Parameter,
    StructDefinition,
    DataMember,
    StructMethod,
    OperatorOverload,
    ConverterDefinition,
};

#[derive(Debug)]
pub struct Program {
    pub imports: Vec<ImportStatement>,
    pub globals: Vec<GlobalVariable>,
    pub structs: Vec<StructDefinition>,
    pub functions: Vec<FunctionDefinition>,
}

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Result<Program, String> {
        let mut imports = Vec::new();
        let mut globals = Vec::new();
        let mut structs = Vec::new();
        let mut functions = Vec::new();
        
        while !self.is_at_end() {
            if self.check(&TokenType::Import) {
                imports.push(self.parse_import()?);
            } else if self.check(&TokenType::Namespace) {
                self.parse_namespace(&mut globals, &mut structs, &mut functions)?;
            } else if self.check(&TokenType::Export) && self.check_ahead(1, &TokenType::Let) {
                globals.push(self.parse_global_variable_with_namespace(None)?);
            } else if self.check(&TokenType::Let) {
                globals.push(self.parse_global_variable_with_namespace(None)?);
            } else if self.check(&TokenType::Export) && self.check_ahead(1, &TokenType::Struct) {
                structs.push(self.parse_struct_with_namespace(None)?);
            } else if self.check(&TokenType::Struct) {
                structs.push(self.parse_struct_with_namespace(None)?);
            } else if self.check(&TokenType::Export) && self.check_ahead(1, &TokenType::Fn) {
                functions.push(self.parse_function_with_namespace(None)?);
            } else if self.check(&TokenType::Fn) {
                functions.push(self.parse_function_with_namespace(None)?);
            } else {
                return Err(format!("Expected 'import', 'let', 'struct', 'namespace', or 'fn', got {:?}", self.peek()));
            }
        }
        
        Ok(Program { imports, globals, structs, functions })
    }

    fn parse_import(&mut self) -> Result<ImportStatement, String> {
        self.consume(TokenType::Import, "Expected 'import'")?;
        
        // Parse the path: lib.math.add or lib.math.{add, sub}
        let mut path = Vec::new();
        path.push(self.consume_identifier("Expected module path")?);
        
        while self.match_token(&TokenType::Dot) {
            // Check if this is a wildcard or brace after dot
            if self.check(&TokenType::Star) {
                self.advance();
                self.consume(TokenType::Semicolon, "Expected ';' after import")?;
                return Ok(ImportStatement {
                    path,
                    items: ImportItem::Wildcard,
                });
            } else if self.check(&TokenType::LeftBrace) {
                // import lib.math.{add, sub} or import lib.math.{namespace::add, namespace::sub}
                self.advance();
                let mut items = Vec::new();
                
                // Parse first item (could be namespace::identifier)
                let mut item = self.consume_identifier_or_keyword("Expected identifier")?;
                if self.match_token(&TokenType::DoubleColon) {
                    let second = self.consume_identifier_or_keyword("Expected identifier after ::")?;
                    item = format!("{}::{}", item, second);
                }
                items.push(item);
                
                while self.match_token(&TokenType::Comma) {
                    let mut item = self.consume_identifier_or_keyword("Expected identifier")?;
                    if self.match_token(&TokenType::DoubleColon) {
                        let second = self.consume_identifier_or_keyword("Expected identifier after ::")?;
                        item = format!("{}::{}", item, second);
                    }
                    items.push(item);
                }
                
                self.consume(TokenType::RightBrace, "Expected '}'")?;
                self.consume(TokenType::Semicolon, "Expected ';' after import")?;
                
                return Ok(ImportStatement {
                    path,
                    items: ImportItem::Specific(items),
                });
            } else {
                path.push(self.consume_identifier("Expected identifier")?);
            }
        }
        
        // Single item import: import lib.math.add;
        if let Some(last) = path.pop() {
            self.consume(TokenType::Semicolon, "Expected ';' after import")?;
            Ok(ImportStatement {
                path,
                items: ImportItem::Single(last),
            })
        } else {
            Err("Invalid import path".to_string())
        }
    }
    
    /*
    fn parse_global_variable(&mut self) -> Result<GlobalVariable, String> {
        let is_exported = self.match_token(&TokenType::Export);
        
        self.consume(TokenType::Let, "Expected 'let'")?;
        let name = self.consume_identifier("Expected variable name")?;
        
        let var_type = if self.match_token(&TokenType::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };
        
        self.consume(TokenType::Equal, "Expected '=' in global variable declaration")?;
        let value = self.parse_expression()?;
        self.consume(TokenType::Semicolon, "Expected ';' after global variable declaration")?;
        
        Ok(GlobalVariable {
            is_exported,
            name,
            var_type,
            value,
        })
    }
    */
    
    fn parse_namespace(
        &mut self,
        globals: &mut Vec<GlobalVariable>,
        structs: &mut Vec<StructDefinition>,
        functions: &mut Vec<FunctionDefinition>,
    ) -> Result<(), String> {
        self.consume(TokenType::Namespace, "Expected 'namespace'")?;
        let namespace_name = self.consume_identifier_or_keyword("Expected namespace name")?;
        self.consume(TokenType::LeftBrace, "Expected '{' after namespace name")?;
        
        // Parse contents of namespace
        while !self.check(&TokenType::RightBrace) {
            if self.check(&TokenType::Export) && self.check_ahead(1, &TokenType::Let) {
                globals.push(self.parse_global_variable_with_namespace(Some(&namespace_name))?);
            } else if self.check(&TokenType::Let) {
                globals.push(self.parse_global_variable_with_namespace(Some(&namespace_name))?);
            } else if self.check(&TokenType::Export) && self.check_ahead(1, &TokenType::Struct) {
                structs.push(self.parse_struct_with_namespace(Some(&namespace_name))?);
            } else if self.check(&TokenType::Struct) {
                structs.push(self.parse_struct_with_namespace(Some(&namespace_name))?);
            } else if self.check(&TokenType::Export) && self.check_ahead(1, &TokenType::Fn) {
                functions.push(self.parse_function_with_namespace(Some(&namespace_name))?);
            } else if self.check(&TokenType::Fn) {
                functions.push(self.parse_function_with_namespace(Some(&namespace_name))?);
            } else {
                return Err(format!("Expected 'let', 'struct', or 'fn' in namespace, got {:?}", self.peek()));
            }
        }
        
        self.consume(TokenType::RightBrace, "Expected '}' after namespace")?;
        Ok(())
    }
    
    fn parse_global_variable_with_namespace(&mut self, namespace: Option<&str>) -> Result<GlobalVariable, String> {
        let is_exported = self.match_token(&TokenType::Export);
        
        self.consume(TokenType::Let, "Expected 'let'")?;
        let base_name = self.consume_identifier("Expected variable name")?;
        
        let name = if let Some(ns) = namespace {
            format!("{}::{}", ns, base_name)
        } else {
            base_name
        };
        
        let var_type = if self.match_token(&TokenType::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };
        
        self.consume(TokenType::Equal, "Expected '=' in global variable declaration")?;
        let value = self.parse_expression()?;
        self.consume(TokenType::Semicolon, "Expected ';' after global variable declaration")?;
        
        Ok(GlobalVariable {
            is_exported,
            name,
            var_type,
            value,
        })
    }
    
    fn parse_struct_with_namespace(&mut self, namespace: Option<&str>) -> Result<StructDefinition, String> {
        let is_exported = self.match_token(&TokenType::Export);
        
        self.consume(TokenType::Struct, "Expected 'struct'")?;
        
        let base_name = self.consume_identifier("Expected struct name")?;
        
        // Parse generic type parameters <T, U, V>
        let type_parameters = if self.match_token(&TokenType::Less) {
            let mut params = Vec::new();
            loop {
                let param = self.consume_identifier("Expected type parameter name")?;
                params.push(param);
                
                if !self.match_token(&TokenType::Comma) {
                    break;
                }
            }
            self.consume(TokenType::Greater, "Expected '>' after type parameters")?;
            params
        } else {
            Vec::new()
        };
        
        let name = if let Some(ns) = namespace {
            format!("{}::{}", ns, base_name)
        } else {
            base_name
        };
        
        self.consume(TokenType::LeftBrace, "Expected '{' after struct name")?;
        
        let mut data_members = Vec::new();
        let mut methods = Vec::new();
        let mut operators = Vec::new();
        let mut converters = Vec::new();
        
        // Parse the four sections
        while !self.check(&TokenType::RightBrace) {
            if self.match_token(&TokenType::Data) {
                self.consume(TokenType::Colon, "Expected ':' after 'data'")?;
                data_members = self.parse_data_section()?;
            } else if self.match_token(&TokenType::Functions) {
                self.consume(TokenType::Colon, "Expected ':' after 'functions'")?;
                methods = self.parse_functions_section(&name)?;
            } else if self.match_token(&TokenType::Operations) {
                self.consume(TokenType::Colon, "Expected ':' after 'operations'")?;
                operators = self.parse_operations_section()?;
            } else if self.match_token(&TokenType::Converters) {
                self.consume(TokenType::Colon, "Expected ':' after 'converters'")?;
                converters = self.parse_converters_section()?;
            } else {
                return Err(format!("Expected 'data', 'functions', 'operations', or 'converters', got {:?}", self.peek()));
            }
        }
        
        self.consume(TokenType::RightBrace, "Expected '}' after struct definition")?;
        
        Ok(StructDefinition {
            is_exported,
            name,
            type_parameters,
            data_members,
            methods,
            operators,
            converters,
        })
    }
    
    fn parse_function_with_namespace(&mut self, namespace: Option<&str>) -> Result<FunctionDefinition, String> {
        let is_exported = self.match_token(&TokenType::Export);
        
        self.consume(TokenType::Fn, "Expected 'fn'")?;
        
        let base_name = self.consume_identifier("Expected function name")?;
        let name = if let Some(ns) = namespace {
            format!("{}::{}", ns, base_name)
        } else {
            base_name
        };
        
        self.consume(TokenType::Colon, "Expected ':' after function name")?;
        
        let return_type = self.parse_type()?;
        
        self.consume(TokenType::LeftParen, "Expected '(' after return type")?;
        
        let parameters = self.parse_parameters()?;
        
        self.consume(TokenType::RightParen, "Expected ')' after parameters")?;
        
        self.consume(TokenType::LeftBrace, "Expected '{' before function body")?;
        
        let body = self.parse_block()?;
        
        self.consume(TokenType::RightBrace, "Expected '}' after function body")?;
        
        Ok(FunctionDefinition {
            is_exported,
            name,
            return_type,
            parameters,
            body,
        })
    }
    
    /*
    fn parse_struct(&mut self) -> Result<StructDefinition, String> {
        let is_exported = self.match_token(&TokenType::Export);
        
        self.consume(TokenType::Struct, "Expected 'struct'")?;
        
        let name = self.consume_identifier("Expected struct name")?;
        
        // Parse generic type parameters <T, U, V>
        let type_parameters = if self.match_token(&TokenType::Less) {
            let mut params = Vec::new();
            loop {
                let param = self.consume_identifier("Expected type parameter name")?;
                params.push(param);
                
                if !self.match_token(&TokenType::Comma) {
                    break;
                }
            }
            self.consume(TokenType::Greater, "Expected '>' after type parameters")?;
            params
        } else {
            Vec::new()
        };
        
        self.consume(TokenType::LeftBrace, "Expected '{' after struct name")?;
        
        let mut data_members = Vec::new();
        let mut methods = Vec::new();
        let mut operators = Vec::new();
        let mut converters = Vec::new();
        
        // Parse the four sections
        while !self.check(&TokenType::RightBrace) {
            if self.match_token(&TokenType::Data) {
                self.consume(TokenType::Colon, "Expected ':' after 'data'")?;
                data_members = self.parse_data_section()?;
            } else if self.match_token(&TokenType::Functions) {
                self.consume(TokenType::Colon, "Expected ':' after 'functions'")?;
                methods = self.parse_functions_section(&name)?;
            } else if self.match_token(&TokenType::Operations) {
                self.consume(TokenType::Colon, "Expected ':' after 'operations'")?;
                operators = self.parse_operations_section()?;
            } else if self.match_token(&TokenType::Converters) {
                self.consume(TokenType::Colon, "Expected ':' after 'converters'")?;
                converters = self.parse_converters_section()?;
            } else {
                return Err(format!("Expected 'data', 'functions', 'operations', or 'converters', got {:?}", self.peek()));
            }
        }
        
        self.consume(TokenType::RightBrace, "Expected '}' after struct definition")?;
        
        Ok(StructDefinition {
            is_exported,
            name,
            type_parameters,
            data_members,
            methods,
            operators,
            converters,
        })
    }
    */
    
    fn parse_data_section(&mut self) -> Result<Vec<DataMember>, String> {
        let mut members = Vec::new();
        
        while !self.check(&TokenType::Functions) 
            && !self.check(&TokenType::Operations)
            && !self.check(&TokenType::Converters)
            && !self.check(&TokenType::RightBrace) {
            
            let name = self.consume_identifier("Expected member name")?;
            self.consume(TokenType::Colon, "Expected ':' after member name")?;
            let member_type = self.parse_type()?;
            
            // Check for default value
            let default_value = if self.match_token(&TokenType::Equal) {
                Some(self.parse_expression()?)
            } else {
                None
            };
            
            // Check for accessors -> (get, set, const, static)
            let mut accessors = Vec::new();
            
            if self.match_token(&TokenType::Arrow) {
                self.consume(TokenType::LeftParen, "Expected '(' after '->'")?;
                
                loop {
                    if self.match_token(&TokenType::Get) {
                        accessors.push(PropertyAccessor::Get);
                    } else if self.match_token(&TokenType::Set) {
                        accessors.push(PropertyAccessor::Set);
                    } else {
                        return Err(format!("Expected 'get', 'set', 'const', or 'static', got {:?}", self.peek()));
                    }
                    
                    if !self.match_token(&TokenType::Comma) {
                        break;
                    }
                }
                
                self.consume(TokenType::RightParen, "Expected ')' after accessors")?;
            }
            
            members.push(DataMember {
                name,
                member_type,
                default_value,
                accessors,
            });
        }
        
        Ok(members)
    }
    
    fn parse_functions_section(&mut self, struct_name: &str) -> Result<Vec<StructMethod>, String> {
        let mut methods = Vec::new();
        
        // Extract base name from potentially namespaced struct name
        let base_struct_name = if let Some(pos) = struct_name.rfind("::") {
            &struct_name[pos + 2..]
        } else {
            struct_name
        };
        
        while !self.check(&TokenType::Operations)
            && !self.check(&TokenType::Converters)
            && !self.check(&TokenType::RightBrace) {
            
            // Check for 'export' keyword
            let is_exported = self.match_token(&TokenType::Export);
            
            // Check for 'default' keyword (for constructors)
            let is_default_constructor = self.match_token(&TokenType::Default);
            
            self.match_token(&TokenType::Fn); // Optional 'fn' for regular methods
            
            let name = self.consume_identifier("Expected method name")?;
            
            // Constructor or method?
            if name == base_struct_name {
                // Constructor - use the full struct name (with namespace if present)
                self.consume(TokenType::LeftParen, "Expected '(' after constructor name")?;
                let parameters = self.parse_parameters()?;
                self.consume(TokenType::RightParen, "Expected ')' after parameters")?;
                
                // Default constructor body or explicit body
                let body = if is_default_constructor {
                    // Generate automatic assignment body
                    Vec::new() // Will be handled in interpreter
                } else {
                    self.consume(TokenType::LeftBrace, "Expected '{' before constructor body")?;
                    let body = self.parse_block()?;
                    self.consume(TokenType::RightBrace, "Expected '}' after constructor body")?;
                    body
                };
                
                methods.push(StructMethod {
                    is_exported,
                    is_default_constructor,
                    name: struct_name.to_string(), // Use full struct name including namespace
                    return_type: Type::Void, // Constructors are special
                    parameters,
                    body,
                });
            } else {
                // Regular method or static function
                self.consume(TokenType::Colon, "Expected ':' after method name")?;
                let return_type = self.parse_type()?;
                self.consume(TokenType::LeftParen, "Expected '(' after return type")?;
                let parameters = self.parse_parameters()?;
                self.consume(TokenType::RightParen, "Expected ')' after parameters")?;
                self.consume(TokenType::LeftBrace, "Expected '{' before method body")?;
                let body = self.parse_block()?;
                self.consume(TokenType::RightBrace, "Expected '}' after method body")?;
                
                methods.push(StructMethod {
                    is_exported,
                    is_default_constructor: false,
                    name,
                    return_type,
                    parameters,
                    body,
                });
            }
        }
        
        Ok(methods)
    }
    
    fn parse_operations_section(&mut self) -> Result<Vec<OperatorOverload>, String> {
        let mut operators = Vec::new();
        
        while !self.check(&TokenType::Converters) && !self.check(&TokenType::RightBrace) {
            let is_exported = self.match_token(&TokenType::Export);
            
            self.consume(TokenType::Operation, "Expected 'operation'")?;
            
            // Parse operator as a string literal
            let operator = if let TokenType::StringLiteral(op) = &self.peek().token_type {
                let op = op.clone();
                self.advance();
                op
            } else {
                return Err(format!("Expected string literal for operator, got {:?}", self.peek()));
            };
            
            self.consume(TokenType::LeftParen, "Expected '(' after operator")?;
            
            let param_name = self.consume_identifier("Expected parameter name")?;
            self.consume(TokenType::Colon, "Expected ':' after parameter name")?;
            let param_type = self.parse_type()?;
            
            self.consume(TokenType::RightParen, "Expected ')' after parameter")?;
            
            self.consume(TokenType::LeftBrace, "Expected '{' before operator body")?;
            let body = self.parse_block()?;
            self.consume(TokenType::RightBrace, "Expected '}' after operator body")?;
            
            operators.push(OperatorOverload {
                is_exported,
                operator,
                parameter: Parameter {
                    name: param_name,
                    param_type,
                },
                body,
            });
        }
        
        Ok(operators)
    }
    
    fn parse_converters_section(&mut self) -> Result<Vec<ConverterDefinition>, String> {
        let mut converters = Vec::new();
        
        while !self.check(&TokenType::RightBrace) {
            let is_exported = self.match_token(&TokenType::Export);
            
            self.consume(TokenType::Converter, "Expected 'converter'")?;
            
            let target_type = self.parse_type()?;
            
            self.consume(TokenType::LeftParen, "Expected '(' after converter type")?;
            self.consume(TokenType::RightParen, "Expected ')' after '('")?;
            
            self.consume(TokenType::LeftBrace, "Expected '{' before converter body")?;
            let body = self.parse_block()?;
            self.consume(TokenType::RightBrace, "Expected '}' after converter body")?;
            
            converters.push(ConverterDefinition {
                is_exported,
                target_type,
                body,
            });
        }
        
        Ok(converters)
    }
    
    /*
    fn parse_function(&mut self) -> Result<FunctionDeclaration, String> {
        let is_exported = self.match_token(&TokenType::Export);
        
        self.consume(TokenType::Fn, "Expected 'fn'")?;
        
        let name = self.consume_identifier("Expected function name")?;
        
        self.consume(TokenType::Colon, "Expected ':' after function name")?;
        
        let return_type = self.parse_type()?;
        
        self.consume(TokenType::LeftParen, "Expected '(' after return type")?;
        
        let parameters = self.parse_parameters()?;
        
        self.consume(TokenType::RightParen, "Expected ')' after parameters")?;
        
        self.consume(TokenType::LeftBrace, "Expected '{' before function body")?;
        
        let body = self.parse_block()?;
        
        self.consume(TokenType::RightBrace, "Expected '}' after function body")?;
        
        Ok(FunctionDeclaration {
            is_exported,
            name,
            return_type,
            parameters,
            body,
        })
    }
    */
    
    fn parse_parameters(&mut self) -> Result<Vec<Parameter>, String> {
        let mut parameters = Vec::new();
        
        if self.check(&TokenType::RightParen) {
            return Ok(parameters);
        }
        
        loop {
            let name = self.consume_identifier("Expected parameter name")?;
            self.consume(TokenType::Colon, "Expected ':' after parameter name")?;
            let param_type = self.parse_type()?;
            
            parameters.push(Parameter { name, param_type });
            
            if !self.match_token(&TokenType::Comma) {
                break;
            }
        }
        
        Ok(parameters)
    }
    
    fn parse_type(&mut self) -> Result<Type, String> {
        let base_type = match &self.peek().token_type {
            TokenType::Int8 => { self.advance(); Type::Int8 }
            TokenType::Int16 => { self.advance(); Type::Int16 }
            TokenType::Int32 => { self.advance(); Type::Int32 }
            TokenType::Int64 => { self.advance(); Type::Int64 }
            TokenType::Int128 => { self.advance(); Type::Int128 }
            TokenType::UInt8 => { self.advance(); Type::Uint8 }
            TokenType::UInt16 => { self.advance(); Type::Uint16 }
            TokenType::UInt32 => { self.advance(); Type::Uint32 }
            TokenType::UInt64 => { self.advance(); Type::Uint64 }
            TokenType::UInt128 => { self.advance(); Type::Uint128 }
            TokenType::Float32 => { self.advance(); Type::Float32 }
            TokenType::Float64 => { self.advance(); Type::Float64 }
            TokenType::Char => { self.advance(); Type::Char }
            TokenType::String => { self.advance(); Type::String }
            TokenType::Bool => { self.advance(); Type::Bool }
            TokenType::Void => { self.advance(); Type::Void }
            TokenType::Identifier(name) => {
                let type_name = name.clone();
                self.advance();
                Type::Custom(type_name)
            }
            _ => return Err(format!("Expected type, got {:?}", self.peek().token_type)),
        };
        
        // Check for array type
        if self.match_token(&TokenType::LeftBracket) {
            self.consume(TokenType::RightBracket, "Expected ']' after '['")?;
            Ok(Type::Array(Box::new(base_type)))
        } else {
            Ok(base_type)
        }
    }
    
    fn parse_block(&mut self) -> Result<Vec<Statement>, String> {
        let mut statements = Vec::new();
        
        while !self.check(&TokenType::RightBrace) && !self.is_at_end() {
            statements.push(self.parse_statement()?);
        }
        
        Ok(statements)
    }
    
    fn parse_statement_without_semicolon(&mut self) -> Result<Statement, String> {
        // For use in for loop increment: parse assignment/increment/decrement without consuming semicolon
        if let TokenType::Identifier(name) = &self.peek().token_type {
            let name = name.clone();
            self.advance();
            
            // Check for increment/decrement
            if self.check(&TokenType::PlusPlus) {
                self.advance(); // Consume ++
                return Ok(Statement::Increment { target: Expression::Identifier(name) });
            }
            
            if self.check(&TokenType::MinusMinus) {
                self.advance(); // Consume --
                return Ok(Statement::Decrement { target: Expression::Identifier(name) });
            }
            
            // Check for compound assignment
            if self.check(&TokenType::PlusEqual) || self.check(&TokenType::MinusEqual) ||
               self.check(&TokenType::StarEqual) || self.check(&TokenType::SlashEqual) ||
               self.check(&TokenType::PercentEqual) {
                let operator = match &self.peek().token_type {
                    TokenType::PlusEqual => CompoundOperator::AddAssign,
                    TokenType::MinusEqual => CompoundOperator::SubAssign,
                    TokenType::StarEqual => CompoundOperator::MulAssign,
                    TokenType::SlashEqual => CompoundOperator::DivAssign,
                    TokenType::PercentEqual => CompoundOperator::ModAssign,
                    _ => unreachable!(),
                };
                self.advance(); // Consume compound operator
                let value = self.parse_expression()?;
                return Ok(Statement::CompoundAssignment { target: name, operator, value });
            }
            
            // Regular assignment
            if self.check(&TokenType::Equal) {
                self.advance(); // Consume =
                let value = self.parse_expression()?;
                return Ok(Statement::Assignment { name, value });
            } else {
                return Err("Expected '=', '+=', '-=', '*=', '/=', '%=', '++', or '--' in for loop increment".to_string());
            }
        }
        Err("Expected identifier in for loop increment".to_string())
    }
    
    fn parse_statement(&mut self) -> Result<Statement, String> {
        if self.match_token(&TokenType::Ret) {
            return self.parse_return_statement();
        }
        
        if self.match_token(&TokenType::Let) {
            return self.parse_variable_declaration();
        }
        
        if self.match_token(&TokenType::If) {
            return self.parse_if_statement();
        }
        
        if self.match_token(&TokenType::While) {
            return self.parse_while_statement();
        }
        
        if self.match_token(&TokenType::For) {
            return self.parse_for_statement();
        }
        
        if self.match_token(&TokenType::Do) {
            return self.parse_do_while_statement();
        }
        
        if self.match_token(&TokenType::Loop) {
            return self.parse_loop_statement();
        }
        
        if self.match_token(&TokenType::Break) {
            self.consume(TokenType::Semicolon, "Expected ';' after break")?;
            return Ok(Statement::Break);
        }
        
        if self.match_token(&TokenType::Continue) {
            self.consume(TokenType::Semicolon, "Expected ';' after continue")?;
            return Ok(Statement::Continue);
        }
        
        // Try to parse as assignment (identifier = expr OR object.member = expr OR array[index] = expr)
        // Or compound assignment (identifier += expr, etc.)
        // Or increment/decrement (identifier++, identifier--)
        // We need to parse the left side and check for =, +=, -=, etc.
        let saved_pos = self.current;
        
        // Parse what could be the left-hand side of an assignment
        let maybe_lhs = self.parse_expression();
        
        if let Ok(lhs) = maybe_lhs {
            // Check for compound assignment operators
            if self.check(&TokenType::PlusEqual) || self.check(&TokenType::MinusEqual) ||
               self.check(&TokenType::StarEqual) || self.check(&TokenType::SlashEqual) ||
               self.check(&TokenType::PercentEqual) {
                let operator = match &self.peek().token_type {
                    TokenType::PlusEqual => CompoundOperator::AddAssign,
                    TokenType::MinusEqual => CompoundOperator::SubAssign,
                    TokenType::StarEqual => CompoundOperator::MulAssign,
                    TokenType::SlashEqual => CompoundOperator::DivAssign,
                    TokenType::PercentEqual => CompoundOperator::ModAssign,
                    _ => unreachable!(),
                };
                self.advance(); // Consume compound operator
                let value = self.parse_expression()?;
                self.consume(TokenType::Semicolon, "Expected ';' after compound assignment")?;
                
                // Only allow compound assignment for identifiers
                if let Expression::Identifier(name) = lhs {
                    return Ok(Statement::CompoundAssignment { target: name, operator, value });
                } else {
                    return Err("Compound assignment only supported for identifiers".to_string());
                }
            }
            
            // Check for increment/decrement
            if self.check(&TokenType::PlusPlus) {
                self.advance(); // Consume ++
                self.consume(TokenType::Semicolon, "Expected ';' after increment")?;
                return Ok(Statement::Increment { target: lhs });
            }
            
            if self.check(&TokenType::MinusMinus) {
                self.advance(); // Consume --
                self.consume(TokenType::Semicolon, "Expected ';' after decrement")?;
                return Ok(Statement::Decrement { target: lhs });
            }
            
            if self.check(&TokenType::Equal) {
                self.advance(); // Consume =
                let value = self.parse_expression()?;
                self.consume(TokenType::Semicolon, "Expected ';' after assignment")?;
                
                // Check if lhs is a simple identifier, member access, or array index
                match lhs {
                    Expression::Identifier(name) => {
                        return Ok(Statement::Assignment { name, value });
                    }
                    Expression::MemberAccess { object, member } => {
                        return Ok(Statement::MemberAssignment { object: *object, member, value });
                    }
                    Expression::ArrayIndex { array, index } => {
                        return Ok(Statement::ArrayAssignment { array: *array, index: *index, value });
                    }
                    _ => {
                        return Err("Left side of assignment must be an identifier, member access, or array index".to_string());
                    }
                }
            }
            
            // Not an assignment, it's just an expression statement
            self.consume(TokenType::Semicolon, "Expected ';' after expression")?;
            return Ok(Statement::Expression(lhs));
        }
        
        // Restore position and return error from parse_expression
        self.current = saved_pos;
        let expr = self.parse_expression()?;
        self.consume(TokenType::Semicolon, "Expected ';' after expression")?;
        Ok(Statement::Expression(expr))
    }
    
    fn parse_return_statement(&mut self) -> Result<Statement, String> {
        let value = self.parse_expression()?;
        self.consume(TokenType::Semicolon, "Expected ';' after return statement")?;
        Ok(Statement::Return(value))
    }
    
    fn parse_variable_declaration(&mut self) -> Result<Statement, String> {
        let name = self.consume_identifier("Expected variable name")?;
        
        let var_type = if self.match_token(&TokenType::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };
        
        self.consume(TokenType::Equal, "Expected '=' in variable declaration")?;
        
        let value = self.parse_expression()?;
        
        self.consume(TokenType::Semicolon, "Expected ';' after variable declaration")?;
        
        Ok(Statement::VariableDeclaration {
            name,
            var_type,
            value,
        })
    }
    
    fn parse_if_statement(&mut self) -> Result<Statement, String> {
        // Parse condition expression (parentheses are handled by expression parser)
        let condition = self.parse_expression()?;
        
        // Parse then block (either single statement or block with braces)
        let then_block = if self.check(&TokenType::LeftBrace) {
            self.advance();
            let block = self.parse_block()?;
            self.consume(TokenType::RightBrace, "Expected '}' after if block")?;
            block
        } else {
            // Single statement without braces
            vec![self.parse_statement()?]
        };
        
        // Parse elif branches
        let mut elif_branches = Vec::new();
        while self.match_token(&TokenType::Elif) {
            let elif_condition = self.parse_expression()?;
            
            let elif_block = if self.check(&TokenType::LeftBrace) {
                self.advance();
                let block = self.parse_block()?;
                self.consume(TokenType::RightBrace, "Expected '}' after elif block")?;
                block
            } else {
                vec![self.parse_statement()?]
            };
            
            elif_branches.push((elif_condition, elif_block));
        }
        
        // Parse optional else block
        let else_block = if self.match_token(&TokenType::Else) {
            let block = if self.check(&TokenType::LeftBrace) {
                self.advance();
                let block = self.parse_block()?;
                self.consume(TokenType::RightBrace, "Expected '}' after else block")?;
                block
            } else {
                vec![self.parse_statement()?]
            };
            Some(block)
        } else {
            None
        };
        
        Ok(Statement::If {
            condition,
            then_block,
            elif_branches,
            else_block,
        })
    }
    
    fn parse_while_statement(&mut self) -> Result<Statement, String> {
        // Parse condition
        let condition = self.parse_expression()?;
        
        // Parse body (either single statement or block with braces)
        let body = if self.check(&TokenType::LeftBrace) {
            self.advance();
            let block = self.parse_block()?;
            self.consume(TokenType::RightBrace, "Expected '}' after while block")?;
            block
        } else {
            vec![self.parse_statement()?]
        };
        
        Ok(Statement::While { condition, body })
    }
    
    fn parse_for_statement(&mut self) -> Result<Statement, String> {
        // Two syntaxes:
        // 1. for item in array {}  (for-in loop)
        // 2. for let i = 0; i < 10; i + 1 {}  (C-style for loop)
        
        // Check if this is a for-in loop (for identifier in ... or for identifier: Type in ...)
        if self.check(&TokenType::Identifier(String::new())) {
            let checkpoint = self.current;
            self.advance();
            // Check for either "in" directly or ": Type in"
            if self.check(&TokenType::In) || self.check(&TokenType::Colon) {
                // This is a for-in loop: for item in array or for item: Type in array
                self.current = checkpoint; // Reset to re-parse identifier
                
                let variable = if let TokenType::Identifier(name) = &self.advance().token_type {
                    name.clone()
                } else {
                    return Err("Expected identifier in for-in loop".to_string());
                };
                
                // Optional type annotation: for item: Type in array
                let var_type = if self.match_token(&TokenType::Colon) {
                    Some(self.parse_type()?)
                } else {
                    None
                };
                
                self.consume(TokenType::In, "Expected 'in' after variable in for-in loop")?;
                
                let iterable = self.parse_expression()?;
                
                // Parse body
                let body = if self.check(&TokenType::LeftBrace) {
                    self.advance();
                    let block = self.parse_block()?;
                    self.consume(TokenType::RightBrace, "Expected '}' after for-in block")?;
                    block
                } else {
                    vec![self.parse_statement()?]
                };
                
                return Ok(Statement::ForIn {
                    variable,
                    var_type,
                    iterable,
                    body,
                });
            } else {
                // Not a for-in loop, reset and continue with C-style for
                self.current = checkpoint;
            }
        }
        
        // C-style for loop: for let i = 0; i < 10; i + 1 {}
        if !self.match_token(&TokenType::Let) {
            return Err("Expected 'let' or identifier in for loop".to_string());
        }
        let init = Box::new(self.parse_variable_declaration()?);
        
        // Parse condition (no semicolon needed, already consumed by var decl)
        let condition = self.parse_expression()?;
        self.consume(TokenType::Semicolon, "Expected ';' after for loop condition")?;
        
        // Parse increment statement (assignment like i = i + 1)
        let increment = Box::new(self.parse_statement_without_semicolon()?);
        
        // Parse body
        let body = if self.check(&TokenType::LeftBrace) {
            self.advance();
            let block = self.parse_block()?;
            self.consume(TokenType::RightBrace, "Expected '}' after for block")?;
            block
        } else {
            vec![self.parse_statement()?]
        };
        
        Ok(Statement::For {
            init,
            condition,
            increment,
            body,
        })
    }
    
    fn parse_do_while_statement(&mut self) -> Result<Statement, String> {
        // Parse body
        let body = if self.check(&TokenType::LeftBrace) {
            self.advance();
            let block = self.parse_block()?;
            self.consume(TokenType::RightBrace, "Expected '}' after do block")?;
            block
        } else {
            vec![self.parse_statement()?]
        };
        
        // Parse while keyword
        self.consume(TokenType::While, "Expected 'while' after do block")?;
        
        // Parse condition
        let condition = self.parse_expression()?;
        
        // Consume semicolon
        self.consume(TokenType::Semicolon, "Expected ';' after do-while statement")?;
        
        Ok(Statement::DoWhile { body, condition })
    }
    
    fn parse_loop_statement(&mut self) -> Result<Statement, String> {
        // Parse body
        let body = if self.check(&TokenType::LeftBrace) {
            self.advance();
            let block = self.parse_block()?;
            self.consume(TokenType::RightBrace, "Expected '}' after loop block")?;
            block
        } else {
            vec![self.parse_statement()?]
        };
        
        Ok(Statement::Loop { body })
    }
    
    fn parse_expression(&mut self) -> Result<Expression, String> {
        self.parse_or()
    }
    
    fn parse_or(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_and()?;
        
        while self.match_token(&TokenType::Or) {
            let right = self.parse_and()?;
            left = Expression::Binary {
                left: Box::new(left),
                operator: BinaryOperator::Or,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_and(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_equality()?;
        
        while self.match_token(&TokenType::And) {
            let right = self.parse_equality()?;
            left = Expression::Binary {
                left: Box::new(left),
                operator: BinaryOperator::And,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_equality(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_comparison()?;
        
        while let Some(op) = self.match_tokens(&[TokenType::EqualEqual, TokenType::NotEqual]) {
            let operator = match op {
                TokenType::EqualEqual => BinaryOperator::Equal,
                TokenType::NotEqual => BinaryOperator::NotEqual,
                _ => unreachable!(),
            };
            let right = self.parse_comparison()?;
            left = Expression::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_comparison(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_term()?;
        
        while let Some(op) = self.match_tokens(&[
            TokenType::Less,
            TokenType::LessEqual,
            TokenType::Greater,
            TokenType::GreaterEqual,
        ]) {
            let operator = match op {
                TokenType::Less => BinaryOperator::Less,
                TokenType::LessEqual => BinaryOperator::LessEqual,
                TokenType::Greater => BinaryOperator::Greater,
                TokenType::GreaterEqual => BinaryOperator::GreaterEqual,
                _ => unreachable!(),
            };
            let right = self.parse_term()?;
            left = Expression::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_term(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_factor()?;
        
        while let Some(op) = self.match_tokens(&[TokenType::Plus, TokenType::Minus]) {
            let operator = match op {
                TokenType::Plus => BinaryOperator::Add,
                TokenType::Minus => BinaryOperator::Subtract,
                _ => unreachable!(),
            };
            let right = self.parse_factor()?;
            left = Expression::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_factor(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_unary()?;
        
        while let Some(op) = self.match_tokens(&[TokenType::Star, TokenType::Slash, TokenType::Percent]) {
            let operator = match op {
                TokenType::Star => BinaryOperator::Multiply,
                TokenType::Slash => BinaryOperator::Divide,
                TokenType::Percent => BinaryOperator::Modulo,
                _ => unreachable!(),
            };
            let right = self.parse_unary()?;
            left = Expression::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_unary(&mut self) -> Result<Expression, String> {
        if let Some(op) = self.match_tokens(&[TokenType::Not, TokenType::Minus]) {
            let operator = match op {
                TokenType::Not => UnaryOperator::Not,
                TokenType::Minus => UnaryOperator::Negate,
                _ => unreachable!(),
            };
            let operand = self.parse_unary()?;
            return Ok(Expression::Unary {
                operator,
                operand: Box::new(operand),
            });
        }
        
        self.parse_postfix()
    }
    
    fn parse_postfix(&mut self) -> Result<Expression, String> {
        let mut expr = self.parse_primary()?;
        
        // Handle postfix operations like array indexing and method calls
        loop {
            if self.check(&TokenType::LeftBracket) {
                self.advance(); // consume '['
                let index = self.parse_expression()?;
                self.consume(TokenType::RightBracket, "Expected ']' after array index")?;
                expr = Expression::ArrayIndex {
                    array: Box::new(expr),
                    index: Box::new(index),
                };
            } else if self.check(&TokenType::Dot) {
                self.advance(); // consume '.'
                
                // Expect member/method name (identifier)
                let member_name = if let TokenType::Identifier(name) = &self.peek().token_type {
                    let n = name.clone();
                    self.advance();
                    n
                } else {
                    return Err("Expected member/method name after '.'".to_string());
                };
                
                // Check if this is a method call (has '(') or just member access
                if self.check(&TokenType::LeftParen) {
                    self.advance(); // consume '('
                    let arguments = self.parse_function_arguments()?;
                    self.consume(TokenType::RightParen, "Expected ')' after method arguments")?;
                    
                    expr = Expression::MethodCall {
                        object: Box::new(expr),
                        method: member_name,
                        arguments,
                    };
                } else {
                    // Just member access (field access)
                    expr = Expression::MemberAccess {
                        object: Box::new(expr),
                        member: member_name,
                    };
                }
            } else {
                break;
            }
        }
        
        Ok(expr)
    }
    
    fn parse_primary(&mut self) -> Result<Expression, String> {
        match &self.peek().token_type {
            TokenType::IntLiteral(n) => {
                let val = *n;
                self.advance();
                Ok(Expression::IntLiteral(val))
            }
            TokenType::FloatLiteral(f) => {
                let val = *f;
                self.advance();
                Ok(Expression::FloatLiteral(val))
            }
            TokenType::CharLiteral(c) => {
                let val = *c;
                self.advance();
                Ok(Expression::CharLiteral(val))
            }
            TokenType::StringLiteral(s) => {
                let val = s.clone();
                self.advance();
                Ok(Expression::StringLiteral(val))
            }
            TokenType::FormattedStringLiteral(s) => {
                let template = s.clone();
                self.advance();
                let parts = self.parse_formatted_string(&template)?;
                Ok(Expression::FormattedString(parts))
            }
            TokenType::True => {
                self.advance();
                Ok(Expression::BoolLiteral(true))
            }
            TokenType::False => {
                self.advance();
                Ok(Expression::BoolLiteral(false))
            }
            TokenType::This => {
                self.advance();
                Ok(Expression::This)
            }
            // Handle type casts with type keywords (int32(x), float64(y), etc.)
            TokenType::Int8 | TokenType::Int16 | TokenType::Int32 | TokenType::Int64 | TokenType::Int128 |
            TokenType::UInt8 | TokenType::UInt16 | TokenType::UInt32 | TokenType::UInt64 | TokenType::UInt128 |
            TokenType::Float32 | TokenType::Float64 | TokenType::Char | TokenType::String | TokenType::Bool | TokenType::Void => {
                let target_type = self.parse_type()?;
                if self.check(&TokenType::LeftParen) {
                    self.advance(); // consume '('
                    let value = self.parse_expression()?;
                    self.consume(TokenType::RightParen, "Expected ')' after type cast")?;
                    Ok(Expression::TypeCast {
                        target_type,
                        value: Box::new(value),
                    })
                } else {
                    Err("Type name must be followed by '(' for type cast".to_string())
                }
            }
            TokenType::Identifier(name) => {
                let mut val = name.clone();
                self.advance();
                
                // Check for namespace resolution (identifier::identifier)
                if self.check(&TokenType::DoubleColon) {
                    self.advance(); // consume '::'
                    let member_name = self.consume_identifier("Expected identifier after '::'")?;
                    val = format!("{}::{}", val, member_name);
                }
                
                // Check for generic type arguments (identifier<Type1, Type2>)
                // Only parse as generics if followed by a type keyword or identifier and not just a comparison
                // Heuristic: generics are followed by LeftParen (constructor call) after the closing >
                if self.check(&TokenType::Less) {
                    // Save position in case we need to backtrack
                    let saved_pos = self.current;
                    self.advance(); // consume '<'
                    
                    // Try to parse as generic type arguments
                    let mut type_args = Vec::new();
                    let mut is_generic = true;
                    
                    // Try to parse types
                    loop {
                        match self.parse_type() {
                            Ok(ty) => type_args.push(ty),
                            Err(_) => {
                                // Failed to parse type, this is probably a comparison
                                is_generic = false;
                                break;
                            }
                        }
                        
                        if !self.match_token(&TokenType::Comma) {
                            break;
                        }
                    }
                    
                    // Check if followed by > and then (
                    if is_generic && self.check(&TokenType::Greater) {
                        self.advance(); // consume '>'
                        
                        // Generics are typically followed by ( for constructor calls
                        if self.check(&TokenType::LeftParen) {
                            // Encode the generic instance as a special identifier
                            // Format: StructName<Type1,Type2>
                            let type_args_str = type_args.iter()
                                .map(|t| format!("{:?}", t))
                                .collect::<Vec<_>>()
                                .join(",");
                            val = format!("{}<{}>", val, type_args_str);
                        } else {
                            // Not followed by (, probably not a generic constructor call
                            // Backtrack
                            self.current = saved_pos;
                        }
                    } else {
                        // Not a valid generic syntax, backtrack
                        self.current = saved_pos;
                    }
                }
                
                // Check if this is a function call
                if self.check(&TokenType::LeftParen) {
                    self.advance(); // consume '('
                    let arguments = self.parse_function_arguments()?;
                    self.consume(TokenType::RightParen, "Expected ')' after function arguments")?;
                    Ok(Expression::FunctionCall {
                        name: val,
                        arguments,
                    })
                } else {
                    Ok(Expression::Identifier(val))
                }
            }
            // Allow keywords that might be used as namespace names
            TokenType::Functions | TokenType::Data | TokenType::Operations | 
            TokenType::Converters | TokenType::Struct => {
                let keyword_name = match self.peek().token_type {
                    TokenType::Functions => "functions",
                    TokenType::Data => "data",
                    TokenType::Operations => "operations",
                    TokenType::Converters => "converters",
                    TokenType::Struct => "structs",
                    _ => unreachable!(),
                };
                self.advance();
                
                // Must be followed by :: for namespace resolution
                if self.check(&TokenType::DoubleColon) {
                    self.advance(); // consume '::'
                    let member_name = self.consume_identifier("Expected identifier after '::'")?;
                    let val = format!("{}::{}", keyword_name, member_name);
                    
                    // Check if this is a function call
                    if self.check(&TokenType::LeftParen) {
                        self.advance(); // consume '('
                        let arguments = self.parse_function_arguments()?;
                        self.consume(TokenType::RightParen, "Expected ')' after function arguments")?;
                        Ok(Expression::FunctionCall {
                            name: val,
                            arguments,
                        })
                    } else {
                        Ok(Expression::Identifier(val))
                    }
                } else {
                    Err(format!("Keyword '{}' cannot be used as identifier without namespace resolution (::)", keyword_name))
                }
            }
            TokenType::LeftBrace => {
                self.advance();
                let elements = self.parse_array_elements()?;
                self.consume(TokenType::RightBrace, "Expected '}' after array elements")?;
                Ok(Expression::ArrayLiteral(elements))
            }
            TokenType::LeftBracket => {
                self.advance();
                // Array with size: [size]
                let size_expr = self.parse_expression()?;
                self.consume(TokenType::RightBracket, "Expected ']' after array size")?;
                Ok(Expression::ArrayAllocation(Box::new(size_expr)))
            }
            TokenType::LeftParen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.consume(TokenType::RightParen, "Expected ')' after expression")?;
                Ok(expr)
            }
            _ => Err(format!("Unexpected token: {:?}", self.peek().token_type)),
        }
    }
    
    fn parse_array_elements(&mut self) -> Result<Vec<Expression>, String> {
        let mut elements = Vec::new();
        
        if self.check(&TokenType::RightBrace) {
            return Ok(elements);
        }
        
        loop {
            elements.push(self.parse_expression()?);
            
            if !self.match_token(&TokenType::Comma) {
                break;
            }
        }
        
        Ok(elements)
    }
    
    fn parse_function_arguments(&mut self) -> Result<Vec<Expression>, String> {
        let mut arguments = Vec::new();
        
        if self.check(&TokenType::RightParen) {
            return Ok(arguments);
        }
        
        loop {
            arguments.push(self.parse_expression()?);
            
            if !self.match_token(&TokenType::Comma) {
                break;
            }
        }
        
        Ok(arguments)
    }

    fn parse_formatted_string(&self, template: &str) -> Result<Vec<FormatPart>, String> {
        let mut parts = Vec::new();
        let chars: Vec<char> = template.chars().collect();
        let mut i = 0;
        let mut current_literal = String::new();
        
        while i < chars.len() {
            if chars[i] == '{' {
                if i + 1 < chars.len() && chars[i + 1] == '{' {
                    current_literal.push('{');
                    i += 2;
                    continue;
                }
                
                if !current_literal.is_empty() {
                    parts.push(FormatPart::Literal(current_literal.clone()));
                    current_literal.clear();
                }
                
                i += 1;
                let expr_start = i;
                let mut brace_count = 1;
                while i < chars.len() && brace_count > 0 {
                    if chars[i] == '{' {
                        brace_count += 1;
                    } else if chars[i] == '}' {
                        brace_count -= 1;
                    }
                    if brace_count > 0 {
                        i += 1;
                    }
                }
                
                if brace_count != 0 {
                    return Err("Unclosed brace in formatted string".to_string());
                }
                
                let expr_str: String = chars[expr_start..i].iter().collect();
                let mut lexer = Lexer::new(&expr_str);
                let tokens = lexer.tokenize()
                    .map_err(|e| format!("Error in formatted string expression: {}", e))?;
                let mut parser = Parser::new(tokens);
                let expr = parser.parse_expression()
                    .map_err(|e| format!("Error parsing formatted string expression: {}", e))?;
                
                parts.push(FormatPart::Expression(Box::new(expr)));
                i += 1;
            } else if chars[i] == '}' {
                if i + 1 < chars.len() && chars[i + 1] == '}' {
                    current_literal.push('}');
                    i += 2;
                    continue;
                } else {
                    return Err("Unmatched '}' in formatted string".to_string());
                }
            } else {
                current_literal.push(chars[i]);
                i += 1;
            }
        }
        
        if !current_literal.is_empty() {
            parts.push(FormatPart::Literal(current_literal));
        }
        
        Ok(parts)
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<(), String> {
        if self.check(&token_type) {
            self.advance();
            Ok(())
        } else {
            Err(format!(
                "{} at line {}, column {}. Got {:?}",
                message,
                self.peek().line,
                self.peek().column,
                self.peek().token_type
            ))
        }
    }
    
    fn consume_identifier(&mut self, message: &str) -> Result<String, String> {
        match &self.peek().token_type {
            TokenType::Identifier(name) => {
                let name = name.clone();
                self.advance();
                Ok(name)
            }
            _ => Err(format!(
                "{} at line {}, column {}",
                message,
                self.peek().line,
                self.peek().column
            )),
        }
    }

    fn consume_identifier_or_keyword(&mut self, message: &str) -> Result<String, String> {
        match &self.peek().token_type {
            TokenType::Identifier(name) => {
                let name = name.clone();
                self.advance();
                Ok(name)
            }
            TokenType::Functions => {
                self.advance();
                Ok("functions".to_string())
            }
            TokenType::Data => {
                self.advance();
                Ok("data".to_string())
            }
            TokenType::Operations => {
                self.advance();
                Ok("operations".to_string())
            }
            TokenType::Converters => {
                self.advance();
                Ok("converters".to_string())
            }
            TokenType::Struct => {
                self.advance();
                Ok("structs".to_string())
            }
            _ => Err(format!(
                "{} at line {}, column {}. Got {:?}",
                message,
                self.peek().line,
                self.peek().column,
                self.peek().token_type
            )),
        }
    }


    fn match_token(&mut self, token_type: &TokenType) -> bool {
        if self.check(token_type) {
            self.advance();
            true
        } else {
            false
        }
    }
    
    fn match_tokens(&mut self, token_types: &[TokenType]) -> Option<TokenType> {
        for token_type in token_types {
            if self.check(token_type) {
                let matched = self.peek().token_type.clone();
                self.advance();
                return Some(matched);
            }
        }
        None
    }
    
    fn check(&self, token_type: &TokenType) -> bool {
        if self.is_at_end() {
            false
        } else {
            std::mem::discriminant(&self.peek().token_type) == std::mem::discriminant(token_type)
        }
    }
    
    fn check_ahead(&self, offset: usize, token_type: &TokenType) -> bool {
        let pos = self.current + offset;
        if pos >= self.tokens.len() {
            false
        } else {
            std::mem::discriminant(&self.tokens[pos].token_type) == std::mem::discriminant(token_type)
        }
    }
    
    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        &self.tokens[self.current - 1]
    }
    
    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }
    
    fn is_at_end(&self) -> bool {
        matches!(self.peek().token_type, TokenType::Eof)
    }
}