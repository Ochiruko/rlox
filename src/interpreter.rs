use crate::expr::Expr;
use crate::tokens::Literal;
use crate::tokens::TokenType;

pub struct Interpreter;

impl Interpreter {
    pub fn new() -> Interpreter {
        Interpreter
    }

    /// eval has a result-based error-handling strategy. Because it needs to short-circuit
    /// on errors anyways, there is no need for intermediate error handling solutions.
    pub fn eval(&self, expr: &Expr) -> Result<Literal, String> {
        match expr {
            Expr::Terminal(token) => {
                Ok(token.clone().literal.expect("Expected a Literal (BUG)"))
            }
            Expr::Grouping(expr) => self.eval(&expr),
            Expr::Unary { operator, right } => {
                let right_value = self.eval(&right)?;
                return Ok(match &operator.token_type {
                    TokenType::Minus => {
                        Literal::Number(-unbox_f64(operator.line_number, right_value)?)
                    }
                    TokenType::Bang => Literal::Bool(!unbox_as_bool(right_value)),
                    _ => panic!(
                        "Unknown unary operator (BUG): '{:?}'",
                        operator.token_type
                    ),
                });
            }
            Expr::Binary {
                left,
                operator,
                right,
            } => {
                let left_value = self.eval(&left)?;
                let right_value = self.eval(&right)?;
                return match &operator.token_type {
                    TokenType::Comma => Ok(right_value),
                    TokenType::Minus => binary_number(
                        |l, r| Literal::Number(l - r),
                        operator.line_number,
                        left_value,
                        right_value,
                    ),
                    TokenType::Plus => {
                        binary_plus(operator.line_number, left_value, right_value)
                    }

                    TokenType::Slash => divide_with_report_nan(
                        operator.line_number,
                        left_value,
                        right_value,
                    ),
                    TokenType::Star => binary_number(
                        |l, r| Literal::Number(l * r),
                        operator.line_number,
                        left_value,
                        right_value,
                    ),
                    // Equality is structural.
                    TokenType::BangEqual => Ok(Literal::Bool(left_value != right_value)),
                    TokenType::EqualEqual => Ok(Literal::Bool(left_value == right_value)),
                    TokenType::Greater => binary_number(
                        |l, r| Literal::Bool(l > r),
                        operator.line_number,
                        left_value,
                        right_value,
                    ),
                    TokenType::GreaterEqual => binary_number(
                        |l, r| Literal::Bool(l >= r),
                        operator.line_number,
                        left_value,
                        right_value,
                    ),
                    TokenType::Less => binary_number(
                        |l, r| Literal::Bool(l < r),
                        operator.line_number,
                        left_value,
                        right_value,
                    ),
                    TokenType::LessEqual => binary_number(
                        |l, r| Literal::Bool(l <= r),
                        operator.line_number,
                        left_value,
                        right_value,
                    ),
                    TokenType::And => Ok(Literal::Bool(
                        unbox_as_bool(left_value) && unbox_as_bool(right_value),
                    )),
                    TokenType::Or => Ok(Literal::Bool(
                        unbox_as_bool(left_value) || unbox_as_bool(right_value),
                    )),
                    _ => panic!(
                        "Unknown binary operator (BUG): '{:?}'",
                        operator.token_type
                    ),
                };
            }
        }
    }
}

fn divide_with_report_nan(
    line_number: usize,
    left_value: Literal,
    right_value: Literal,
) -> Result<Literal, String> {
    let left_number = unbox_f64(line_number, left_value)?;
    let right_number = unbox_f64(line_number, right_value)?;
    let result = left_number / right_number;
    if result.is_nan() {
        return Err(runtime_error(line_number, "Cannot divide by zero."));
    }
    return Ok(Literal::Number(result));
}

fn binary_number(
    binary_operation: impl Fn(f64, f64) -> Literal,
    line_number: usize,
    left_value: Literal,
    right_value: Literal,
) -> Result<Literal, String> {
    let left_number = unbox_f64(line_number, left_value)?;
    let right_number = unbox_f64(line_number, right_value)?;
    return Ok(binary_operation(left_number, right_number));
}

fn unbox_as_bool(value: Literal) -> bool {
    match &value {
        Literal::Bool(false) | Literal::Nil => false,
        _ => true,
    }
}

fn unbox_f64(line_number: usize, value: Literal) -> Result<f64, String> {
    match &value {
        Literal::Number(n) => Ok(*n),
        _ => Err(runtime_error(line_number, "Operands must be numbers.")),
    }
}

/// This function is incredibly inefficient, but we can optimize later if we feel like it.
fn binary_plus(
    line_number: usize,
    left_value: Literal,
    right_value: Literal,
) -> Result<Literal, String> {
    let error_message = "Operands must be two numbers or include a string.";
    if left_value.is_string() || right_value.is_string() {
        let l = left_value.pretty_print();
        let r = right_value.pretty_print();
        return Ok(Literal::String(l + r.as_str()));
    } else if let (Literal::Number(l), Literal::Number(r)) = (left_value, right_value) {
        return Ok(Literal::Number(l + r));
    } else {
        return Err(runtime_error(line_number, error_message));
    }
}

/// Mimics the error format in the "Evaluating Expressions" chapter. Note that the error
/// is not newline-terminated.
fn runtime_error(line_number: usize, message: &str) -> String {
    return format!("{message}\n[line {line_number}]");
}
