//! This module implements the scanning phase of the rlox interpreter.
//! The scanner is designed for UTF-8, but should be generic over string
//! encodings.

use crate::config::Config;
use std::{iter::Peekable, str::Chars};

// #[derive(Debug)]
// pub struct ScanError<'a> {
//     pub line_number: usize,
//     pub message: &'a str,
// }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenType {
    // Single-character tokens.
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,

    // One or two character tokens.
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Literals.
    Identifier,
    String,
    Number,

    // Keywords.
    And,
    Class,
    Else,
    False,
    Fun,
    For,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,

    // Special.
    Eof,
}

#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub enum TokenFamily {
    Equality,
    Comparison,
    Term,
    Factor,
    Unary,
    Grouping,
    Terminal,
    SyncPoint,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Literal {
    Bool(bool),
    Nil,
    String(String),
    Identifier(String),
    Number(f64),
}

impl Literal {
    pub fn pretty_print(&self) -> String {
        match &self {
            Literal::Bool(b) => b.to_string(),
            Literal::Nil => String::from("nil"),
            Literal::String(s) => format!("\"{}\"", s.clone()),
            Literal::Identifier(s) => s.clone(),
            Literal::Number(n) => n.to_string().trim_end_matches(".0").to_string(),
        }
    }

    pub fn is_string(&self) -> bool {
        match &self {
            Literal::String(_) => true,
            _ => false,
        }
    }
}

pub fn scan_tokens(cfg: &Config, source_code: &str) -> (Vec<Token>, bool) {
    let scanner = Scanner::new(source_code);
    return scanner.scan_tokens(cfg);
}

#[derive(Clone, Debug)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,
    pub literal: Option<Literal>,
    pub line_number: usize,
}

impl Token {
    pub fn pretty_print(&self) -> String {
        let lexeme_spacing = if self.lexeme.is_empty() { "" } else { " " };
        let literal_spacing = if self.literal.is_none() { "" } else { " " };
        format!(
            "{:?}{}{}{}{}",
            self.token_type,
            lexeme_spacing,
            self.lexeme,
            literal_spacing,
            self.literal
                .as_ref()
                .map_or_else(|| String::new(), |lit| lit.pretty_print())
        )
    }

    pub fn family(&self) -> Option<TokenFamily> {
        match &self.token_type {
            TokenType::LeftParen => None,
            TokenType::RightParen => None,
            TokenType::LeftBrace => None,
            TokenType::RightBrace => None,
            TokenType::Comma => None,
            TokenType::Dot => None,
            TokenType::Minus => Some(TokenFamily::Term),
            TokenType::Plus => Some(TokenFamily::Term),
            TokenType::Semicolon => None,
            TokenType::Slash => Some(TokenFamily::Factor),
            TokenType::Star => Some(TokenFamily::Factor),
            TokenType::Bang => Some(TokenFamily::Unary),
            TokenType::BangEqual => Some(TokenFamily::Equality),
            TokenType::Equal => None,
            TokenType::EqualEqual => Some(TokenFamily::Equality),
            TokenType::Greater => Some(TokenFamily::Comparison),
            TokenType::GreaterEqual => Some(TokenFamily::Comparison),
            TokenType::Less => Some(TokenFamily::Comparison),
            TokenType::LessEqual => Some(TokenFamily::Comparison),
            TokenType::Identifier => None,
            TokenType::String => Some(TokenFamily::Terminal),
            TokenType::Number => Some(TokenFamily::Terminal),
            TokenType::And => None,
            TokenType::Class => Some(TokenFamily::SyncPoint),
            TokenType::Else => None,
            TokenType::False => Some(TokenFamily::Terminal),
            TokenType::Fun => None,
            TokenType::For => None,
            TokenType::If => Some(TokenFamily::SyncPoint),
            TokenType::Nil => Some(TokenFamily::Terminal),
            TokenType::Or => None,
            TokenType::Print => Some(TokenFamily::SyncPoint),
            TokenType::Return => Some(TokenFamily::SyncPoint),
            TokenType::Super => None,
            TokenType::This => Some(TokenFamily::Terminal),
            TokenType::True => Some(TokenFamily::Terminal),
            TokenType::Var => Some(TokenFamily::SyncPoint),
            TokenType::While => Some(TokenFamily::SyncPoint),
            TokenType::Eof => None,
        }
    }

    pub fn new(
        line_number: usize,
        token_type: TokenType,
        lexeme: String,
        literal: Option<Literal>,
    ) -> Token {
        Token {
            token_type,
            lexeme,
            literal,
            line_number,
        }
    }
}

/// Stores the state needed for token scanning. if on_error is true, further
/// errors should be suppressed.
struct Scanner<'a> {
    source_code: Peekable<Chars<'a>>,
    start_position: usize,
    lexeme: String,
    line_number: usize,
    tokens: Vec<Token>,
    had_error: bool,
    on_error: bool,
}

impl<'a> Scanner<'a> {
    pub fn new(source_code: &'a str) -> Scanner<'a> {
        Scanner {
            source_code: source_code.chars().peekable(),
            start_position: 0,
            lexeme: String::new(),
            line_number: 1,
            tokens: Vec::new(),
            had_error: false,
            on_error: false,
        }
    }

    pub fn is_at_end(&mut self) -> bool {
        return self.peek().is_none();
    }

    pub fn scan_tokens(mut self, _cfg: &Config) -> (Vec<Token>, bool) {
        while !self.is_at_end() {
            self.start_position += self.lexeme.len();
            self.lexeme = String::new();
            self.scan_token();
        }
        let eof_token = Token::new(self.line_number, TokenType::Eof, String::new(), None);
        self.tokens.push(eof_token);
        return (self.tokens, self.had_error);
    }

    fn scan_token(&mut self) {
        let mut unexpected_char_error = false;
        match self.advance() {
            '(' => self.add_token(TokenType::LeftParen),
            ')' => self.add_token(TokenType::RightParen),
            '{' => self.add_token(TokenType::LeftBrace),
            '}' => self.add_token(TokenType::RightBrace),
            ',' => self.add_token(TokenType::Comma),
            '.' => self.add_token(TokenType::Dot),
            '-' => self.add_token(TokenType::Minus),
            '+' => self.add_token(TokenType::Plus),
            ';' => self.add_token(TokenType::Semicolon),
            '*' => self.add_token(TokenType::Star),
            '!' => {
                if self.match_char('=') {
                    self.add_token(TokenType::BangEqual)
                } else {
                    self.add_token(TokenType::Bang)
                }
            }
            '=' => {
                if self.match_char('=') {
                    self.add_token(TokenType::EqualEqual)
                } else {
                    self.add_token(TokenType::Equal)
                }
            }
            '<' => {
                if self.match_char('=') {
                    self.add_token(TokenType::LessEqual)
                } else {
                    self.add_token(TokenType::Less)
                }
            }
            '>' => {
                if self.match_char('=') {
                    self.add_token(TokenType::GreaterEqual)
                } else {
                    self.add_token(TokenType::Greater)
                }
            }
            '/' => {
                if self.match_char('/') {
                    // A comment goes until the end of the line.
                    while self.peek() != Some('\n') && !self.is_at_end() {
                        self.advance();
                    }
                } else {
                    self.add_token(TokenType::Slash);
                }
            }
            ' ' | '\r' | '\t' => (),
            '\n' => self.line_number += 1,
            '"' => self.scan_string(),
            'a'..='z' | 'A'..='Z' | '_' => self.scan_identifier(),
            '0'..='9' => self.scan_number(),
            _ => unexpected_char_error = true,
        }
        if !self.on_error && unexpected_char_error {
            self.report_scan_error(self.line_number, "Unexpected character");
        }
    }

    fn scan_identifier(&mut self) {
        while self.peek().map_or_else(|| false, |c| is_alphanumeric(c)) {
            self.advance();
        }

        match self.lexeme.as_str() {
            "and" => self.add_token(TokenType::And),
            "class" => self.add_token(TokenType::Class),
            "else" => self.add_token(TokenType::Else),
            "false" => self.add_token_literal(TokenType::False, Literal::Bool(false)),
            "for" => self.add_token(TokenType::For),
            "fun" => self.add_token(TokenType::Fun),
            "if" => self.add_token(TokenType::If),
            "nil" => self.add_token_literal(TokenType::Nil, Literal::Nil),
            "or" => self.add_token(TokenType::Or),
            "print" => self.add_token(TokenType::Print),
            "return" => self.add_token(TokenType::Return),
            "super" => self.add_token(TokenType::Super),
            "this" => self.add_token(TokenType::This),
            "true" => self.add_token_literal(TokenType::True, Literal::Bool(true)),
            "var" => self.add_token(TokenType::Var),
            "while" => self.add_token(TokenType::While),
            _ => {
                let literal = Literal::Identifier(self.lexeme.clone());
                self.add_token_literal(TokenType::Identifier, literal);
            }
        }
    }

    /// Scan the pattern `(\d+) | (\d+)\. | (\d+\.\d+)`. In the case of:
    ///
    /// 1|3 => Adds the capture_result.parse::<f64>() to tokens as a Number.
    /// 2   => Same as last, but also adds Dot to tokens.
    fn scan_number(&mut self) {
        while self.peek().map_or_else(|| false, |c| c.is_ascii_digit()) {
            self.advance();
        }

        if self.match_char('.') {
            if self.peek().map_or_else(|| false, |c| c.is_ascii_digit()) {
                while self.peek().map_or_else(|| false, |c| c.is_ascii_digit()) {
                    self.advance();
                }

                let number = Literal::Number(
                    self.lexeme
                        .parse::<f64>()
                        .expect("parse::<f64> did not recognize number (BUG)"),
                );

                self.add_token_literal(TokenType::Number, number);
            } else {
                // Strip the dot
                self.lexeme = String::from(self.lexeme.strip_suffix(".").unwrap());

                let number = Literal::Number(
                    self.lexeme
                        .parse::<f64>()
                        .expect("parse::<f64> did not recognize number (BUG)"),
                );
                self.add_token_literal(TokenType::Number, number);
                self.lexeme = String::from(".");
                self.add_token(TokenType::Dot);
            }
        } else {
            let number = Literal::Number(
                self.lexeme
                    .parse::<f64>()
                    .expect("parse::<f64> did not recognize number (BUG)"),
            );

            self.add_token_literal(TokenType::Number, number);
        }
    }

    fn scan_string(&mut self) {
        while !(self.match_char('"') || self.is_at_end()) {
            if self.peek() == Some('\n') {
                self.line_number += 1;
            }
            self.advance();
        }

        if self.is_at_end() {
            self.report_scan_error(self.line_number, "unterminated string.");
            return;
        }

        let trimmed_value = Literal::String(
            self.lexeme
                .strip_prefix("\"")
                .unwrap()
                .strip_suffix("\"")
                .unwrap()
                .to_string(),
        );

        self.add_token_literal(TokenType::String, trimmed_value);
    }

    fn peek(&mut self) -> Option<char> {
        self.source_code.peek().map(|x| *x)
    }

    fn add_token(&mut self, token_type: TokenType) {
        self.tokens.push(Token::new(
            self.line_number,
            token_type,
            self.lexeme.clone(),
            None,
        ))
    }

    fn add_token_literal(&mut self, token_type: TokenType, literal: Literal) {
        self.tokens.push(Token::new(
            self.line_number,
            token_type,
            self.lexeme.clone(),
            Some(literal),
        ))
    }

    fn report_scan_error(&mut self, line_number: usize, message: &str) {
        println!("{}", fmt_error(line_number, "", message));
        self.had_error = true;
    }

    fn match_char(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.advance();
            return true;
        } else {
            return false;
        }
    }

    /// Progresses the iterator by and returns one char.
    ///
    /// Precondition:
    /// ```rust
    /// assert!(!self.source_code.is_at_end())
    /// ```
    fn advance(&mut self) -> char {
        let next_char = self
            .source_code
            .next()
            .expect("!self.source_code.is_at_end() is a precondition.");
        self.lexeme.push(next_char);
        return next_char;
    }
}

fn is_alphanumeric(c: char) -> bool {
    match c {
        'a'..='z' | 'A'..='Z' | '0'..='9' | '_' => true,
        _ => false,
    }
}

fn fmt_error(line_number: usize, at: &str, message: &str) -> String {
    format!(
        "[line {}] Error{}{}: {}",
        line_number,
        if at.is_empty() { "" } else { " " },
        at,
        message
    )
}
