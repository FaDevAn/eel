use crate::token::Token;
use crate::token_type::TokenType;


/// Lexer struct for tokenizing source code
pub struct Lexer {
    source: Vec<char>,
    current: usize,
    line: usize,
    column: usize,
}


/// Implementation of the Lexer
impl Lexer {
    /// Creates a new Lexer instance with the provided source code
    pub fn new(source_code: &str) -> Self {
        Lexer {
            source: source_code.chars().collect(),
            current: 0,
            line: 1,
            column: 1,
        }
    }


    /// Tokenizes the source code and returns a vector of tokens
    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens: Vec<Token> = Vec::new();

        while !self.is_at_end() {
            self.skip_whitespace();
            if self.current >= self.source.len() {
                break;
            }

            let token = self.next_token()?;
            tokens.push(token);
        }

        tokens.push(Token::new(TokenType::Eof, self.line, self.column));
        Ok(tokens)
    }


    /// Retrieves the next token from the source code
    fn next_token(&mut self) -> Result<Token, String> {
        let line = self.line;
        let column = self.column;
        let ch = self.advance();

        let token_type = match ch {
            // Delimiters
            '(' => TokenType::LeftParen,
            ')' => TokenType::RightParen,
            '[' => TokenType::LeftBracket,
            ']' => TokenType::RightBracket,
            '{' => TokenType::LeftBrace,
            '}' => TokenType::RightBrace,
            ';' => TokenType::Semicolon,
            ':' => {
                if self.peek() == ':' {
                    self.advance();
                    TokenType::DoubleColon
                } else {
                    TokenType::Colon
                }
            }
            ',' => TokenType::Comma,
            '.' => TokenType::Dot,

            // Comments and Operators
            '/' => {
                if self.peek() == '/' {
                    self.skip_single_line_comment();
                    return self.next_token();
                } else if self.peek() == '*' {
                    self.skip_multi_line_comment();
                    return self.next_token();
                } else {
                    TokenType::Slash
                }
            }
            '+' => {
                if self.peek() == '+' {
                    self.advance();
                    TokenType::PlusPlus
                } else if self.peek() == '=' {
                    self.advance();
                    TokenType::PlusEqual
                } else {
                    TokenType::Plus
                }
            }
            '-' => {
                if self.peek() == '-' {
                    self.advance();
                    TokenType::MinusMinus
                } else if self.peek() == '>' {
                    self.advance();
                    TokenType::Arrow
                }
                else if self.peek() == '=' {
                    self.advance();
                    TokenType::MinusEqual
                } else {
                    TokenType::Minus
                }
            }
            '*' => {
                if self.peek() == '*' {
                    self.advance();
                    TokenType::StarStar
                } else if self.peek() == '=' {
                    self.advance();
                    TokenType::StarEqual
                } else {
                    TokenType::Star
                }
            }
            '%' => {
                if self.peek() == '=' {
                    self.advance();
                    TokenType::PercentEqual
                } else {
                    TokenType::Percent
                }
            }
            '=' => {
                if self.peek() == '=' {
                    self.advance();
                    TokenType::EqualEqual
                } else {
                    TokenType::Equal
                }
            }
            '!' => {
                if self.peek() == '=' {
                    self.advance();
                    TokenType::NotEqual
                } else {
                    TokenType::Not
                }
            }
            '<' => {
                if self.peek() == '=' {
                    self.advance();
                    TokenType::LessEqual
                } else {
                    TokenType::Less
                }
            }
            '>' => {
                if self.peek() == '=' {
                    self.advance();
                    TokenType::GreaterEqual
                } else {
                    TokenType::Greater
                }
            }
            '&' => {
                if self.peek() == '&' {
                    self.advance();
                    TokenType::And
                } else {
                    return Err(format!("tmp"));
                }
            }
            '|' => {
                if self.peek() == '|' {
                    self.advance();
                    TokenType::Or
                } else {
                    return Err(format!("tmp"));
                }
            }

            // String Literals
            '"' => {
                let string_value = self.read_string()?;
                TokenType::StringLiteral(string_value)
            }

            // Character Literals
            '\'' => {
                let char_value = self.read_char()?;
                TokenType::CharLiteral(char_value)
            }

            // Number Literals
            '0'..='9' => {
                self.read_number(ch)?
            }

            // Identifiers and Keywords
            'a'..='z' | 'A'..='Z' | '_' => {
                let word = self.read_word(ch);

                if word == "f" && self.peek() == '"' {
                    self.advance();
                    let string_value = self.read_string()?;
                    TokenType::FormattedStringLiteral(string_value)
                }
                else {
                    self.read_keyword_or_identifier(word)
                }
            }

            // Error case
            _ => return Err(format!("Error 000004:\nUnexpected character '{}' at {}, {}", ch, line, column)),
        };

        Ok(Token::new(token_type, line, column))
    }


    /// Reads a string literal from the source code
    fn read_string(&mut self) -> Result<String, String> {
        let mut result = String::new();
        
        while !self.is_at_end() && self.peek() != '"' {
            let ch = self.advance();
            if ch == '\\' {
                // Escape sequence
                if self.is_at_end() {
                    return Err("Unexpected end of file in escape sequence".to_string());
                }
                match self.advance() {
                    'n' => result.push('\n'),
                    't' => result.push('\t'),
                    'r' => result.push('\r'),
                    '\\' => result.push('\\'),
                    '"' => result.push('"'),
                    '0' => result.push('\0'),
                    c => return Err(format!("Error 000001:\nInvalid escape sequence: \\{}", c)),
                }
            } else {
                result.push(ch);
            }
        }
        
        if self.is_at_end() {
            return Err("Error 000001".to_string());
        }
        
        self.advance();
        Ok(result)
    }


    fn read_char(&mut self) -> Result<char, String> {
        if self.is_at_end() {
            return Err("Unexpected end of file in character literal".to_string());
        }
        
        let ch = self.advance();
        let result = if ch == '\\' {
            if self.is_at_end() {
                return Err("Unexpected end of file in escape sequence".to_string());
            }
            match self.advance() {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                '\\' => '\\',
                '\'' => '\'',
                '0' => '\0',
                c => return Err(format!("Invalid escape sequence: \\{}", c)),
            }
        } else {
            ch
        };
        
        if self.is_at_end() || self.advance() != '\'' {
            return Err("Unterminated character literal".to_string());
        }
        
        Ok(result)
    }


    /// Reads a number literal from the source code
    fn read_number(&mut self, first: char) -> Result<TokenType, String> {
        let mut num_str = String::new();
        num_str.push(first);
        let mut is_float = false;
        
        while !self.is_at_end() {
            match self.peek() {
                '0'..='9' => {
                    num_str.push(self.advance());
                }
                '.' => {
                    if self.current + 1 < self.source.len() && self.source[self.current + 1].is_ascii_digit() {
                        is_float = true;
                        num_str.push(self.advance());
                        while !self.is_at_end() {
                            match self.peek() {
                                '0'..='9' => {
                                    num_str.push(self.advance());
                                }
                                _ => break,
                            }
                        }
                    }
                    break;
                }
                _ => break,
            }
        }
        
        if is_float {
            num_str.parse::<f64>()
                .map(TokenType::FloatLiteral)
                .map_err(|_| format!("Error 000002:\nInvalid floating point number: {}", num_str))
        } else {
            num_str.parse::<i128>()
                .map(TokenType::IntLiteral)
                .map_err(|_| format!("Error 000003:\nInvalid integer number: {}", num_str))
        }
    }


    /// Reads a word from the source code
    fn read_word(&mut self, first_char: char) -> String {
        let mut word = String::new();
        word.push(first_char);

        while !self.is_at_end() {
            let ch = self.peek();
            if ch.is_alphanumeric() || ch == '_' {
                word.push(self.advance());
            } else {
                break;
            }
        }

        word
    }



    fn read_keyword_or_identifier(&self, word: String) -> TokenType {
        match word.as_str() {
            "fn" => TokenType::Fn,
            "let" => TokenType::Let,
            "ret" => TokenType::Ret,
            "if" => TokenType::If,
            "elif" => TokenType::Elif,
            "else" => TokenType::Else,
            "while" => TokenType::While,
            "for" => TokenType::For,
            "in" => TokenType::In,
            "do" => TokenType::Do,
            "loop" => TokenType::Loop,
            "break" => TokenType::Break,
            "continue" => TokenType::Continue,
            "true" => TokenType::True,
            "false" => TokenType::False,
            "struct" => TokenType::Struct,
            "data" => TokenType::Data,
            "functions" => TokenType::Functions,
            "operations" => TokenType::Operations,
            "converters" => TokenType::Converters,
            "export" => TokenType::Export,
            "import" => TokenType::Import,
            "namespace" => TokenType::Namespace,
            "default" => TokenType::Default,
            "this" => TokenType::This,
            "operation" => TokenType::Operation,
            "converter" => TokenType::Converter,
            "get" => TokenType::Get,
            "set" => TokenType::Set,
            "int8" => TokenType::Int8,
            "int16" => TokenType::Int16,
            "int32" => TokenType::Int32,
            "int64" => TokenType::Int64,
            "int128" => TokenType::Int128,
            "uint8" => TokenType::UInt8,
            "uint16" => TokenType::UInt16,
            "uint32" => TokenType::UInt32,
            "uint64" => TokenType::UInt64,
            "uint128" => TokenType::UInt128,
            "float32" => TokenType::Float32,
            "float64" => TokenType::Float64,
            "char" => TokenType::Char,
            "string" => TokenType::String,
            "bool" => TokenType::Bool,
            "void" => TokenType::Void,
            _       => TokenType::Identifier(word),
        }
    }


    /// Advances the lexer by one character and returns it
    fn advance(&mut self) -> char {
        let ch = self.source[self.current];
        self.current += 1;
        self.column += 1;
        ch
    }


    /// Skips single-line comments in the source code
    fn skip_single_line_comment(&mut self) {
        while !self.is_at_end() && self.peek() != '\n' {
            self.advance();
        }
        self.skip_whitespace();
    }


    /// Skips multi-line comments in the source code
    fn skip_multi_line_comment(&mut self) {
        self.advance();
        loop {
            if self.is_at_end() {
                break;
            }
            if self.peek() == '*' && self.peek_amount(1) == '/' {
                self.advance();
                self.advance();
                break;
            } else {
                if self.peek() == '\n' {
                    self.line += 1;
                    self.column = 1;
                }
                self.advance();
            }
        }
        self.skip_whitespace();
    }


    /// Skips whitespace characters in the source code
    fn skip_whitespace(&mut self) {
        while !self.is_at_end() {
            let ch = self.peek();
            match ch {
                ' ' | '\r' | '\t' => {
                    self.advance();
                }
                '\n' => {
                    self.line += 1;
                    self.column = 1;
                    self.advance();
                }
                _ => break,
            }
        }
    }

    /// Peeks ahead by a specified amount without consuming characters
    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.source[self.current]
        }
    }

    fn peek_amount(&self, amount: usize) -> char {
        if self.current + amount >= self.source.len() {
            '\0'
        } else {
            self.source[self.current + amount]
        }
    }


    /// Checks if the lexer has reached the end of the source code
    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }
}