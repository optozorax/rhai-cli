use crate::engine::{create_engine_with_limits, CompileLimitsArgs};
use std::time::Instant;

#[derive(clap::Args)]
#[command(
    after_help = "Active CLI defaults: compile expr depth = unlimited (0); function expr depth = unlimited (0); call depth = 64. These defaults are identical in debug and release builds unless you override them."
)]
pub struct Args {
    /// Expression or script to evaluate (returns last value)
    pub expr: String,

    /// Output as JSON
    #[arg(long)]
    pub json: bool,

    /// Suppress timing output
    #[arg(long)]
    pub no_timing: bool,

    #[command(flatten)]
    pub compile_limits: CompileLimitsArgs,
}

pub fn execute(args: Args) -> i32 {
    let mut engine = create_engine_with_limits(&args.compile_limits);

    // Capture print output so it doesn't mix with the result line
    let prints = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let prints2 = prints.clone();
    engine.on_print(move |s| {
        let mut lock = prints2.lock().unwrap();
        lock.push_str(s);
        lock.push('\n');
    });

    let t0 = Instant::now();
    let ast = match engine.compile(&args.expr) {
        Ok(ast) => ast,
        Err(e) => {
            let pos = e.1;
            let printed = prints.lock().unwrap().clone();
            let message = super::format_compile_error(&e, &args.compile_limits);
            if args.json {
                println!(
                    "{}",
                    serde_json::json!({
                        "success": false,
                        "stdout": printed,
                        "error_type": "compile",
                        "message": message,
                        "line": pos.line(),
                        "position": pos.position(),
                        "max_expr_depth": args.compile_limits.max_expr_depth,
                        "max_function_expr_depth": args.compile_limits.max_function_expr_depth,
                    })
                );
            } else {
                eprintln!("compile error: {message}");
            }
            return 1;
        }
    };
    let compile_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t1 = Instant::now();
    let result = engine.eval_ast::<rhai::Dynamic>(&ast);
    let eval_ms = t1.elapsed().as_secs_f64() * 1000.0;

    let printed = prints.lock().unwrap().clone();

    match result {
        Ok(value) => {
            if args.json {
                println!(
                    "{}",
                    serde_json::json!({
                        "success": true,
                        "result": value.to_string(),
                        "type": value.type_name(),
                        "stdout": printed,
                        "compile_ms": compile_ms,
                        "eval_ms": eval_ms,
                    })
                );
            } else {
                if !printed.is_empty() {
                    print!("{printed}");
                }
                println!("{value} ({})", value.type_name());
                if !args.no_timing {
                    eprintln!("--- compile: {compile_ms:.3}ms  eval: {eval_ms:.3}ms");
                }
            }
            0
        }
        Err(e) => {
            let pos = e.position();
            if args.json {
                println!(
                    "{}",
                    serde_json::json!({
                        "success": false,
                        "stdout": printed,
                        "error_type": "runtime",
                        "message": e.to_string(),
                        "line": pos.line(),
                        "position": pos.position(),
                        "compile_ms": compile_ms,
                        "eval_ms": eval_ms,
                    })
                );
            } else {
                if !printed.is_empty() {
                    print!("{printed}");
                }
                eprintln!("error: {e}");
                if !args.no_timing {
                    eprintln!("--- compile: {compile_ms:.3}ms  eval: {eval_ms:.3}ms");
                }
            }
            2
        }
    }
}
