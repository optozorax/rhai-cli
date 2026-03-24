use crate::engine::create_engine;

#[derive(clap::Args)]
pub struct Args {
    /// Filter by name substring (case-insensitive)
    #[arg(long)]
    pub filter: Option<String>,

    /// Output as JSON array
    #[arg(long)]
    pub json: bool,
}

pub fn execute(args: Args) -> i32 {
    let engine = create_engine();

    let mut sigs: Vec<String> = engine
        .gen_fn_signatures(true)
        .into_iter()
        .filter(|s: &String| {
            args.filter
                .as_ref()
                .map(|f| s.to_lowercase().contains(&f.to_lowercase()))
                .unwrap_or(true)
        })
        .collect();
    sigs.sort();

    if args.json {
        println!("{}", serde_json::json!({ "functions": sigs }));
    } else if sigs.is_empty() {
        eprintln!("(no functions found)");
    } else if args.filter.is_some() {
        // Filtered: flat list, no noise
        for sig in &sigs {
            println!("{sig}");
        }
    } else {
        // Full list: group by first letter, operators first
        let mut current_header = String::new();
        for sig in &sigs {
            let first = sig.chars().next().unwrap_or(' ');
            let header = if first.is_ascii_alphabetic() {
                first.to_ascii_uppercase().to_string()
            } else {
                "#".to_string()
            };
            if header != current_header {
                if !current_header.is_empty() {
                    println!();
                }
                println!("-- {header} --");
                current_header = header;
            }
            println!("{sig}");
        }
    }

    0
}
