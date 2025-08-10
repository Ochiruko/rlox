use crate::tokens::Token;
use crate::tokens::TokenFamily;
use crate::tokens::TokenType;
use std::iter::Peekable;
use std::slice::Iter;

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
    Variable(Token),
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
            },
            Expr::Variable(name) => {
                todo!()
            },
            Expr::Terminal(token) => token.pretty_print(),
        }
    }
}

type TokenIterator<'a> = Peekable<Iter<'a, Token>>;

// The specification's comparison production is poorly designed; the
// consistency in parsing binary operators gained by allowing (a < b < c)
// despite its runtime invalidity is hardly worth the extra 2 or 3 lines it
// would have cost to change the production to:
//
// ```antlr
// comparison: term ((">" | ">=" | "<" | "<=") term)? ;
// ```
//
// Nonetheless, I chose to adhere to the spec on this issue by default. That
// said, I included a [flag](Config::repeated_comparisons_as_syntax_error) in
// the config to catch this error during parsing. The flag is implemented in
// the [parse_comparisons] function.
pub fn parse_expressions(tokens: &mut TokenIterator) -> Option<Expr> {
    let Some(e) = parse_binary(
        tokens,
        |t| t.token_type == TokenType::Comma,
        parse_equalities,
    ) else {
        // println!("failed to parse an expression; parse failed!");
        return None;
    };
    // println!("successfully parsed an expression.");
    return Some(e);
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
    tokens: &mut TokenIterator,
    is_operator: G,
    parse_next: F,
) -> Option<Expr>
where
    F: Fn(&mut TokenIterator) -> Option<Expr>,
    G: Fn(&Token) -> bool,
{
    let mut expr = parse_next(tokens)?;

    while let Some(operator) = tokens.next_if(|&t| is_operator(t)) {
        let right: Expr = parse_next(tokens)?;
        expr = Expr::binary(expr, operator.clone(), right);
    }

    return Some(expr);
}

fn parse_binary_family<F>(
    tokens: &mut TokenIterator,
    family: TokenFamily,
    parse_next: F,
) -> Option<Expr>
where
    F: Fn(&mut TokenIterator) -> Option<Expr>,
{
    let res = parse_binary(tokens, |t| t.family() == Some(family), parse_next);
    if res.is_none() {
        // println!("failure to parse binary expr of [family <{:?}>]", family);
    } else {
        // println!("successfully parsed binary expr of [family <{:?}>]", family);
    }
    return res;
}

#[inline]
fn parse_equalities(tokens: &mut TokenIterator) -> Option<Expr> {
    parse_binary_family(tokens, TokenFamily::Equality, parse_comparisons)
}

fn parse_comparisons(tokens: &mut TokenIterator) -> Option<Expr> {
    parse_binary_family(tokens, TokenFamily::Comparison, parse_terms)
}

fn parse_terms(tokens: &mut TokenIterator) -> Option<Expr> {
    parse_binary_family(tokens, TokenFamily::Term, parse_factors)
}

fn parse_factors(tokens: &mut TokenIterator) -> Option<Expr> {
    parse_binary_family(tokens, TokenFamily::Factor, parse_unary)
}

fn parse_unary(tokens: &mut TokenIterator) -> Option<Expr> {
    if let Some(operator) = tokens.next_if(|t| t.family() == Some(TokenFamily::Unary)) {
        let right = parse_unary(tokens)?;

        // println!("successfully parsed a unary expr");
        return Some(Expr::unary(operator.clone(), right));
    } else {
        // println!("failed to parse a unary expr");
        return parse_primary(tokens);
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

fn parse_primary(tokens: &mut TokenIterator) -> Option<Expr> {
    if let Some(terminal) = match_family(tokens, TokenFamily::Terminal) {
        // println!("Successfully parsed a primary expr.");
        return Some(Expr::Terminal(terminal.clone()));
    } else if match_type(tokens, TokenType::LeftParen).is_some() {
        let expr = parse_expressions(tokens)?;
        consume(
            tokens,
            TokenType::RightParen,
            "Expect ')' after expression.",
        );
        return Some(Expr::grouping(expr));
    } else {
        report_parse_error(
            tokens.peek().expect(EOF_EXISTS_EXPECTATION_MESSAGE),
            "Expect expression.",
        );
        return None;
    }
}

/// Consumes and returns the requested token if available. Otherwise, reports an error
/// and returns `None`.
fn consume(
    tokens: &mut TokenIterator,
    token_type: TokenType,
    error_message: &str,
) -> Option<Token> {
    match match_type(tokens, token_type) {
        Some(token) => Some(token.clone()),
        None => {
            report_parse_error(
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
/// Additionally, `synchronize` must be called as the last parse in a top-level
/// function that assumes that Eof hasn't been consumed yet.
pub fn synchronize(tokens: &mut TokenIterator) {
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

fn fmt_parse_error(line_number: usize, at: &str, message: &str) -> String {
    format!(
        "[line {}] Error{}{}: {}",
        line_number,
        if at.is_empty() { "" } else { " " },
        at,
        message
    )
}

static EOF_EXISTS_EXPECTATION_MESSAGE: &str = "\
    Only top-level productions should be able to advance past EOF. Either there\n\
    is no EOF Token at the end of tokens, which is a bug in the scanner, or there\n\
    is a non-top-level production that consumes Eof.";

fn report_parse_error(invalid_token: &Token, message: &str) {
    let at = if invalid_token.token_type == TokenType::Eof {
        String::from("at end")
    } else {
        format!("at '{}'", invalid_token.lexeme)
    };
    println!(
        "{}",
        fmt_parse_error(invalid_token.line_number, &at, &message)
    );
}

/// # Lox Grammar:
///
/// ```antlr
///  expression: equality ;
///  equality:   comparison (("!=" | "==") comparison)* ;
/// comparison:  term ((">" | ">=" | "<" | "<=") term)* ;
/// term:        factor (("-" | "+") factor)* ;
/// factor:      unary  (("/" | "*") unary)* ;
/// unary:       ("!" | "-") unary | primary ;
/// primary:     NUMBER | STRING | IDENTIFIER |
///              "true" | "false" |
///               "nil" | "(" expression ")" ;
/// ```
///
/// There are some artifacts from an abandoned effort to improve the syntax of comparisons
/// by making
pub fn parse<'a, 'b>(tokens: &Vec<Token>) -> Option<Expr> {
    let Some(e) = parse_expressions(&mut tokens.iter().peekable()) else {
        // println!("parse failure propagating upwards...");
        return None;
    };
    // println!("parse successful");
    return Some(e);
}
