use crate::engine::{create_engine_with_limits, CompileLimitsArgs};
use rhai::EvalAltResult;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(clap::Args)]
#[command(
    after_help = "Active CLI defaults: compile expr depth = unlimited (0); function expr depth = unlimited (0); call depth = 64; max ops = unlimited (0); max duration = 30s. These defaults are identical in debug and release builds unless you override them."
)]
pub struct Args {
    /// Path to .rhai file ('-' or omit for stdin)
    pub file: Option<String>,

    /// Run inline code instead of a file
    #[arg(short = 'e', long)]
    pub expr: Option<String>,

    /// Suppress timing footer
    #[arg(long)]
    pub no_timing: bool,

    /// Output as JSON (errors, timing, stdout all in one object)
    #[arg(long)]
    pub json: bool,

    /// Max operations before abort (0 = unlimited)
    #[arg(long, default_value = "0")]
    pub max_ops: u64,

    /// Max execution time in seconds (0 = unlimited)
    #[arg(long, default_value = "30.0")]
    pub max_duration: f64,

    #[command(flatten)]
    pub compile_limits: CompileLimitsArgs,
}

pub fn execute(args: Args) -> i32 {
    let code = match super::read_code(args.file.as_deref(), args.expr.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            emit_input_error(args.json, &e);
            return 1;
        }
    };

    let mut engine = create_engine_with_limits(&args.compile_limits);

    engine.set_max_operations(args.max_ops);

    if args.max_duration > 0.0 {
        let deadline = Instant::now() + Duration::from_secs_f64(args.max_duration);
        engine.on_progress(move |_| {
            if Instant::now() >= deadline {
                Some(rhai::Dynamic::from(true))
            } else {
                None
            }
        });
    }

    // In JSON mode, capture print() output into a buffer instead of stdout
    let captured: Option<Arc<Mutex<String>>> = if args.json {
        let buf = Arc::new(Mutex::new(String::new()));
        let buf2 = buf.clone();
        engine.on_print(move |s| {
            let mut lock = buf2.lock().unwrap();
            lock.push_str(s);
            lock.push('\n');
        });
        Some(buf)
    } else {
        None
    };

    let t0 = Instant::now();
    let ast = match engine.compile(&code) {
        Ok(ast) => ast,
        Err(e) => {
            let pos = e.1;
            let message = super::format_compile_error(&e, &args.compile_limits);
            if args.json {
                println!(
                    "{}",
                    serde_json::json!({
                        "success": false,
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
    let result = engine.run_ast(&ast);
    let run_ms = t1.elapsed().as_secs_f64() * 1000.0;

    match result {
        Ok(_) => {
            if args.json {
                let stdout = captured.unwrap().lock().unwrap().clone();
                println!(
                    "{}",
                    serde_json::json!({
                        "success": true,
                        "stdout": stdout,
                        "compile_ms": compile_ms,
                        "run_ms": run_ms,
                    })
                );
            } else if !args.no_timing {
                eprintln!("--- compile: {compile_ms:.3}ms  run: {run_ms:.3}ms");
            }
            0
        }
        Err(e) => {
            let (error_type, exit_code) = classify_error(&e);
            let pos = e.position();
            let stdout = captured
                .map(|c| c.lock().unwrap().clone())
                .unwrap_or_default();
            if args.json {
                println!(
                    "{}",
                    serde_json::json!({
                        "success": false,
                        "stdout": stdout,
                        "error_type": error_type,
                        "message": e.to_string(),
                        "line": pos.line(),
                        "position": pos.position(),
                        "compile_ms": compile_ms,
                        "run_ms": run_ms,
                    })
                );
            } else {
                if !stdout.is_empty() {
                    print!("{stdout}");
                }
                eprintln!("{error_type} error: {e}");
                if !args.no_timing {
                    eprintln!("--- compile: {compile_ms:.3}ms  run: {run_ms:.3}ms");
                }
            }
            exit_code
        }
    }
}

fn classify_error(e: &Box<EvalAltResult>) -> (&'static str, i32) {
    match e.as_ref() {
        EvalAltResult::ErrorTerminated(_, _) => ("timeout", 3),
        EvalAltResult::ErrorTooManyOperations(_) => ("ops_limit", 3),
        _ => ("runtime", 2),
    }
}

fn emit_input_error(json: bool, msg: &str) {
    if json {
        println!(
            "{}",
            serde_json::json!({
                "success": false,
                "error_type": "input",
                "message": msg,
            })
        );
    } else {
        eprintln!("error: {msg}");
    }
}
