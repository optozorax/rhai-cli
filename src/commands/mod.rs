pub mod ast;
pub mod check;
pub mod doc;
pub mod eval;
pub mod list;
pub mod run;

use crate::engine::CompileLimitsArgs;
use rhai::{ParseError, ParseErrorType};
use std::io::Read;

pub fn read_code(file: Option<&str>, expr: Option<&str>) -> Result<String, String> {
    if let Some(e) = expr {
        return Ok(e.to_string());
    }
    match file {
        None | Some("-") => {
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| format!("failed to read stdin: {e}"))?;
            Ok(buf)
        }
        Some(path) => {
            std::fs::read_to_string(path).map_err(|e| format!("failed to read '{path}': {e}"))
        }
    }
}

pub fn format_compile_error(error: &ParseError, limits: &CompileLimitsArgs) -> String {
    match error.err_type() {
        ParseErrorType::ExprTooDeep => format!(
            "{}. Active compile limits: --max-expr-depth={} and --max-function-expr-depth={}. Use 0 for unlimited.",
            error,
            format_limit(limits.max_expr_depth),
            format_limit(limits.max_function_expr_depth),
        ),
        _ => error.to_string(),
    }
}

fn format_limit(value: usize) -> String {
    if value == 0 {
        "unlimited".to_string()
    } else {
        value.to_string()
    }
}
