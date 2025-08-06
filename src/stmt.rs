use std::iter::Peekable;
use std::slice::Iter;

use crate::expr::{self, Expr};
use crate::interpreter::Interpreter;
use crate::tokens::{Token, TokenType};

type TokenIterator<'a> = Peekable<Iter<'a, Token>>;

/// **Lox Statement Grammar**:
/// ```antlr
/// program:   statement* EOF ;
/// statement: exprStmt | printStmt ;
/// exprStmt:  expression ";" ;
/// printStmt: "print" expression ";" ;
/// ```
///
/// **To-do**
/// functions
pub enum Stmt {
    Print(Expr),
    Expr(Expr),
}

impl Stmt {
    pub fn exec(&self, interpreter: &mut Interpreter) -> Result<(), String> {
        match self {
            Stmt::Print(expr) => {
                let expr_value = interpreter.eval(expr);
                match expr_value {
                    Ok(v) => Ok(print!("{}", v.pretty_print())),
                    Err(e) => Err(e),
                }
            },
            Stmt::Expr(expr) => interpreter.eval(expr).map(|_| ())
        }
    }
}

/// Expects tokens to be ended by an EOF. This function and its effective is all but proof that the EOF
/// token should be ripped out.
fn non_eof_next<'a>(tokens: &mut TokenIterator<'a>) -> Option<&'a Token> {
    let Some(next) = tokens.next() else {
        panic!("The token stream ended without an EOF!");
    };
    if next.token_type == TokenType::Eof {
        return None;
    } else {
        return Some(next);
    }
}

/// Expects tokens to be ended by an EOF.
fn non_eof_peek<'a>(tokens: &mut TokenIterator<'a>) -> Option<&'a Token> {
    let Some(next) = tokens.peek() else {
        panic!("The token stream ended without an EOF!");
    };
    if next.token_type == TokenType::Eof {
        return None;
    } else {
        return Some(next);
    }
}

/// Expects tokens to be ended by an EOF.
// Implementation detail: I build a list of statements. If any errors occur, I replace the
// statements with a None, and
pub fn parse(tokens: &mut TokenIterator) -> Option<Vec<Stmt>> {
    let mut maybe_stmts = Some(Vec::new());
    // Every branch of this match needs to be consumptive, or an infinite loop will occur.
    while let Some(token) = non_eof_peek(tokens) {
        let maybe_next_stmt = match token.token_type {
            TokenType::Print => {
                tokens.next();
                expr::parse_expressions(tokens).map(|e| Stmt::Print(e))
            },
            _ => expr::parse_expressions(tokens).map(|e| Stmt::Expr(e)),
        };
        let Some((next_stmt, stmts)) = maybe_next_stmt.zip(maybe_stmts.as_mut()) else {
            maybe_stmts = None;
            continue;
        };
        stmts.push(next_stmt);
    }
    return maybe_stmts;
}
