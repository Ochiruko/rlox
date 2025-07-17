use std::iter::Peekable;
use std::slice::Iter;

use crate::context::Context;
use crate::tokens::Token;
use crate::tokens::TokenFamily;
use crate::tokens::TokenType;

pub enum Expr {
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },
    Grouping(Box<Expr>),
    Unary {
        operator: Token,
        right: Box<Expr>,
    },
    Terminal(Token),
}

impl Expr {
    pub fn binary(left: Expr, operator: Token, right: Expr) -> Expr {
        Expr::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    pub fn unary(operator: Token, right: Expr) -> Expr {
        Expr::Unary {
            operator,
            right: Box::new(right),
        }
    }

    pub fn grouping(e: Expr) -> Expr {
        Expr::Grouping(Box::new(e))
    }

    pub fn pretty_print(&self) -> String {
        match &self {
            Expr::Binary {
                left,
                operator,
                right,
            } => format!(
                "({} {} {})",
                left.pretty_print(),
                operator.lexeme,
                right.pretty_print()
            ),
            Expr::Grouping(expr) => format!("(group {})", expr.pretty_print()),
            Expr::Unary { operator, right } => {
                format!("({} {})", operator.lexeme, right.pretty_print())
            }
            Expr::Terminal(token) => token.pretty_print(),
        }
    }
}

type TokenIterator<'a> = Peekable<Iter<'a, Token>>;

/// # Grammar:
///
/// ```antlr
///  expression: equality ;
///  equality:   comparison (("!=" | "==") comparison)* ;
/// ```
///
/// IF ctx.config.repeated_comparisons_as_syntax_error THEN
/// ```antlr
/// comparison:  term ((">" | ">=" | "<" | "<=") term)? ;
/// ```
/// ELSE
/// ```antlr
/// comparison:  term ((">" | ">=" | "<" | "<=") term)* ;
/// ```
/// END
///
/// ```antlr
/// term:        factor (("-" | "+") factor)* ;
/// factor:      unary  (("/" | "*") unary)* ;
/// unary:       ("!" | "-") unary | primary ;
/// primary:     NUMBER | STRING | "true" | "false" | "nil" | "(" expression ")" ;
/// ```
///
/// ## Criticism:
///
/// The specification's comparison production is poorly designed; the
/// consistency in parsing binary operators gained by allowing (a < b < c)
/// despite its runtime invalidity is hardly worth the extra 2 or 3 lines it
/// would have cost to change the production to:
///
/// ```ebnf
/// comparison -> term ((">" | ">=" | "<" | "<=") term)?
/// ```
///
/// Nonetheless, I chose to adhere to the spec on this issue by default. That
/// said, I included a [flag](Config::repeated_comparisons_as_syntax_error) in
/// the config to catch this error during parsing. The flag is implemented in
/// the [parse_comparisons] function.
fn parse_expressions(ctx: &Context, tokens: &mut TokenIterator) -> Option<Expr> {
    parse_binary(
        ctx,
        tokens,
        |t| t.token_type == TokenType::Comma,
        parse_equalities,
    )
}

/// Parses productions of the form,
///
/// ```antlr
/// family: next (operator next)* ;
/// ```
///
/// where `next` is the production parsed by `parse_next` and `operator` is a
/// token in the `family` [TokenFamily] (see [Token::family] for the mapping from
/// [Token] to [TokenFamily]).
fn parse_binary<F, G>(
    ctx: &Context,
    tokens: &mut TokenIterator,
    is_operator: G,
    parse_next: F,
) -> Option<Expr>
where
    F: Fn(&Context, &mut TokenIterator) -> Option<Expr>,
    G: Fn(&Token) -> bool,
{
    let mut expr = parse_next(ctx, tokens)?;

    while let Some(operator) = tokens.next_if(|&t| is_operator(t)) {
        let right: Expr = parse_next(ctx, tokens)?;
        expr = Expr::binary(expr, operator.clone(), right);
    }

    return Some(expr);
}

fn parse_binary_family<F>(
    ctx: &Context,
    tokens: &mut TokenIterator,
    family: TokenFamily,
    parse_next: F,
) -> Option<Expr>
where
    F: Fn(&Context, &mut TokenIterator) -> Option<Expr>,
{
    parse_binary(ctx, tokens, |t| t.family() == Some(family), parse_next)
}

#[inline]
fn parse_equalities(ctx: &Context, tokens: &mut TokenIterator) -> Option<Expr> {
    parse_binary_family(ctx, tokens, TokenFamily::Equality, parse_comparisons)
}

fn parse_comparisons(ctx: &Context, tokens: &mut TokenIterator) -> Option<Expr> {
    parse_binary_family(ctx, tokens, TokenFamily::Comparison, parse_terms)
}

fn parse_terms(ctx: &Context, tokens: &mut TokenIterator) -> Option<Expr> {
    parse_binary_family(ctx, tokens, TokenFamily::Term, parse_factors)
}

fn parse_factors(ctx: &Context, tokens: &mut TokenIterator) -> Option<Expr> {
    parse_binary_family(ctx, tokens, TokenFamily::Factor, parse_unary)
}

fn parse_unary(ctx: &Context, tokens: &mut TokenIterator) -> Option<Expr> {
    if let Some(operator) = tokens.next_if(|t| t.family() == Some(TokenFamily::Unary)) {
        let right = parse_unary(ctx, tokens)?;

        return Some(Expr::unary(operator.clone(), right));
    } else {
        return parse_primary(ctx, tokens);
    }
}

fn match_type<'a>(
    tokens: &'a mut TokenIterator,
    token_type: TokenType,
) -> Option<&'a Token> {
    tokens.next_if(|t| t.token_type == token_type)
}

fn match_family<'a>(
    tokens: &'a mut TokenIterator,
    token_family: TokenFamily,
) -> Option<&'a Token> {
    tokens.next_if(|t| t.family() == Some(token_family))
}

fn parse_primary(ctx: &Context, tokens: &mut TokenIterator) -> Option<Expr> {
    if let Some(terminal) = match_family(tokens, TokenFamily::Terminal) {
        return Some(Expr::Terminal(terminal.clone()));
    } else if match_type(tokens, TokenType::LeftParen).is_some() {
        let expr = parse_expressions(ctx, tokens)?;
        consume(
            ctx,
            tokens,
            TokenType::RightParen,
            "Expect ')' after expression.",
        );
        return Some(Expr::grouping(expr));
    } else {
        report_parse_error(
            ctx,
            tokens.peek().expect(EOF_EXISTS_EXPECTATION_MESSAGE),
            "Expect expression.",
        );
        return None;
    }
}

/// Consumes and returns the requested token if available. Otherwise, reports an error
/// and returns `None`.
fn consume(
    ctx: &Context,
    tokens: &mut TokenIterator,
    token_type: TokenType,
    error_message: &str,
) -> Option<Token> {
    match match_type(tokens, token_type) {
        Some(token) => Some(token.clone()),
        None => {
            report_parse_error(
                ctx,
                tokens.peek().expect(EOF_EXISTS_EXPECTATION_MESSAGE),
                error_message,
            );
            return None;
        }
    }
}

/// Undefined behaviour if tokens.peek().is_none()
fn peek_is_eof(tokens: &mut TokenIterator) -> bool {
    return tokens
        .peek()
        .expect(EOF_EXISTS_EXPECTATION_MESSAGE)
        .token_type
        == TokenType::Eof;
}

/// This function has the potential to break the rule specified in the
/// EOF_EXISTS_EXPECTATION_MESSAGE. As such, it needs to have preconditions
/// specified before it is actually used anywhere.
///
/// # Precondition:
/// Eof must not have been consumed yet.
///
/// Additionamlly, `synchronize` must be called as the last parse in a top-level
/// function that assumes that Eof hasn't been consumed yet.
fn synchronize(tokens: &mut TokenIterator) {
    // This is the problematic line. Notice how, if called when Eof is the next and
    // last token in tokens, this could break the EOF_EXISTS_EXPECTATION_MESSAGE.
    let mut previous = tokens.next();

    while !peek_is_eof(tokens) {
        if previous.unwrap().token_type == TokenType::Semicolon {
            return;
        }
        if tokens.peek().unwrap().family() == Some(TokenFamily::SyncPoint) {
            return;
        }

        previous = tokens.next();
    }
}

static EOF_EXISTS_EXPECTATION_MESSAGE: &str = "\
    Only top-level productions should be able to advance past EOF. Either there\n\
    is no EOF Token at the end of tokens, which is a bug in the scanner, or there\n\
    is a non-top-level production that consumes Eof.";

fn report_parse_error(ctx: &Context, invalid_token: &Token, message: &str) {
    let at = if invalid_token.token_type == TokenType::Eof {
        String::from("at end")
    } else {
        format!("at '{}'", invalid_token.lexeme)
    };
    ctx.report_error(invalid_token.line_number, &at, &message);
}

pub fn parse<'a, 'b>(ctx: &Context, tokens: &Vec<Token>) -> Option<Expr> {
    parse_expressions(ctx, &mut tokens.iter().peekable())
}
