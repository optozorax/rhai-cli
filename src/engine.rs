use rhai::Engine;

#[derive(clap::Args, Clone, Debug, Default)]
pub struct CompileLimitsArgs {
    /// Max global expression depth during compile (0 = unlimited)
    #[arg(long, default_value_t = 0, help_heading = "Compile Limits")]
    pub max_expr_depth: usize,

    /// Max expression depth inside functions during compile (0 = unlimited)
    #[arg(long, default_value_t = 0, help_heading = "Compile Limits")]
    pub max_function_expr_depth: usize,
}

pub fn create_engine() -> Engine {
    create_engine_with_limits(&CompileLimitsArgs::default())
}

pub fn create_engine_with_limits(limits: &CompileLimitsArgs) -> Engine {
    let mut engine = Engine::new();
    engine.set_max_call_levels(64);
    engine.set_max_expr_depths(limits.max_expr_depth, limits.max_function_expr_depth);
    // Register custom functions/modules here when needed
    engine
}
