#[derive(clap::Args)]
pub struct Args {
    /// Topic to display. Omit to list all topics.
    /// Use "short" for the quick-reference summary, "optimization" for performance tips,
    /// "all" to dump everything.
    pub topic: Option<String>,

    /// Search for a keyword across all topics and print matching lines
    #[arg(long, short = 's')]
    pub search: Option<String>,
}

const SHORT_DOC: &str = include_str!("../short_doc.md");
const OPTIMIZATION_DOC: &str = include_str!("../optimization.md");

const LANGUAGE_DOCS: &[(&str, &str)] = &[
    ("arrays", include_str!("../../book/src/language/arrays.md")),
    (
        "arrays-oob",
        include_str!("../../book/src/language/arrays-oob.md"),
    ),
    (
        "assignment",
        include_str!("../../book/src/language/assignment.md"),
    ),
    (
        "assignment-op",
        include_str!("../../book/src/language/assignment-op.md"),
    ),
    (
        "bit-fields",
        include_str!("../../book/src/language/bit-fields.md"),
    ),
    ("blobs", include_str!("../../book/src/language/blobs.md")),
    (
        "comments",
        include_str!("../../book/src/language/comments.md"),
    ),
    (
        "constants",
        include_str!("../../book/src/language/constants.md"),
    ),
    (
        "convert",
        include_str!("../../book/src/language/convert.md"),
    ),
    ("do", include_str!("../../book/src/language/do.md")),
    (
        "doc-comments",
        include_str!("../../book/src/language/doc-comments.md"),
    ),
    (
        "dynamic",
        include_str!("../../book/src/language/dynamic.md"),
    ),
    (
        "dynamic-tag",
        include_str!("../../book/src/language/dynamic-tag.md"),
    ),
    ("eval", include_str!("../../book/src/language/eval.md")),
    (
        "float-comp",
        include_str!("../../book/src/language/float-comp.md"),
    ),
    (
        "fn-anon",
        include_str!("../../book/src/language/fn-anon.md"),
    ),
    (
        "fn-closure",
        include_str!("../../book/src/language/fn-closure.md"),
    ),
    (
        "fn-curry",
        include_str!("../../book/src/language/fn-curry.md"),
    ),
    (
        "fn-metadata",
        include_str!("../../book/src/language/fn-metadata.md"),
    ),
    (
        "fn-method",
        include_str!("../../book/src/language/fn-method.md"),
    ),
    (
        "fn-namespaces",
        include_str!("../../book/src/language/fn-namespaces.md"),
    ),
    (
        "fn-parent-scope",
        include_str!("../../book/src/language/fn-parent-scope.md"),
    ),
    ("fn-ptr", include_str!("../../book/src/language/fn-ptr.md")),
    ("for", include_str!("../../book/src/language/for.md")),
    (
        "functions",
        include_str!("../../book/src/language/functions.md"),
    ),
    ("global", include_str!("../../book/src/language/global.md")),
    ("if", include_str!("../../book/src/language/if.md")),
    ("in", include_str!("../../book/src/language/in.md")),
    ("iter", include_str!("../../book/src/language/iter.md")),
    (
        "iterator",
        include_str!("../../book/src/language/iterator.md"),
    ),
    ("json", include_str!("../../book/src/language/json.md")),
    (
        "keywords",
        include_str!("../../book/src/language/keywords.md"),
    ),
    ("logic", include_str!("../../book/src/language/logic.md")),
    ("loop", include_str!("../../book/src/language/loop.md")),
    ("num-fn", include_str!("../../book/src/language/num-fn.md")),
    ("num-op", include_str!("../../book/src/language/num-op.md")),
    (
        "numbers",
        include_str!("../../book/src/language/numbers.md"),
    ),
    (
        "object-maps",
        include_str!("../../book/src/language/object-maps.md"),
    ),
    (
        "object-maps-oop",
        include_str!("../../book/src/language/object-maps-oop.md"),
    ),
    (
        "object-maps-missing",
        include_str!("../../book/src/language/object-maps-missing-prop.md"),
    ),
    (
        "overload",
        include_str!("../../book/src/language/overload.md"),
    ),
    (
        "print-debug",
        include_str!("../../book/src/language/print-debug.md"),
    ),
    ("ranges", include_str!("../../book/src/language/ranges.md")),
    ("return", include_str!("../../book/src/language/return.md")),
    ("shadow", include_str!("../../book/src/language/shadow.md")),
    (
        "statement-expression",
        include_str!("../../book/src/language/statement-expression.md"),
    ),
    (
        "statements",
        include_str!("../../book/src/language/statements.md"),
    ),
    (
        "string-fn",
        include_str!("../../book/src/language/string-fn.md"),
    ),
    (
        "string-interp",
        include_str!("../../book/src/language/string-interp.md"),
    ),
    (
        "strings-chars",
        include_str!("../../book/src/language/strings-chars.md"),
    ),
    ("switch", include_str!("../../book/src/language/switch.md")),
    (
        "switch-expression",
        include_str!("../../book/src/language/switch-expression.md"),
    ),
    ("throw", include_str!("../../book/src/language/throw.md")),
    (
        "timestamps",
        include_str!("../../book/src/language/timestamps.md"),
    ),
    (
        "try-catch",
        include_str!("../../book/src/language/try-catch.md"),
    ),
    (
        "type-of",
        include_str!("../../book/src/language/type-of.md"),
    ),
    (
        "values-and-types",
        include_str!("../../book/src/language/values-and-types.md"),
    ),
    (
        "variables",
        include_str!("../../book/src/language/variables.md"),
    ),
    ("while", include_str!("../../book/src/language/while.md")),
];

fn search_docs(keyword: &str) -> i32 {
    let kw = keyword.to_lowercase();
    let mut found = false;

    let all: &[(&str, &str)] = &vec![("short", SHORT_DOC), ("optimization", OPTIMIZATION_DOC)]
        .into_iter()
        .chain(LANGUAGE_DOCS.iter().copied())
        .collect::<Vec<_>>()
        .leak();

    for (name, content) in all {
        let matches: Vec<&str> = content
            .lines()
            .filter(|l| l.to_lowercase().contains(&kw))
            .collect();
        if !matches.is_empty() {
            println!("=== {name} ===");
            for line in matches {
                println!("  {line}");
            }
            found = true;
        }
    }

    if !found {
        eprintln!("no matches for '{keyword}'");
        return 1;
    }
    0
}

fn fmt_size(bytes: usize) -> String {
    if bytes >= 1024 {
        format!("{:.1}KB", bytes as f64 / 1024.0)
    } else {
        format!("{}B", bytes)
    }
}

pub fn execute(args: Args) -> i32 {
    if let Some(keyword) = &args.search {
        return search_docs(keyword);
    }

    match args.topic.as_deref() {
        None => {
            let total: usize = LANGUAGE_DOCS.iter().map(|(_, c)| c.len()).sum::<usize>()
                + SHORT_DOC.len()
                + OPTIMIZATION_DOC.len();
            println!(
                "{:<26} {:>7}  quick-reference summary (start here)",
                "short",
                fmt_size(SHORT_DOC.len())
            );
            println!(
                "{:<26} {:>7}  local performance/optimization guide",
                "optimization",
                fmt_size(OPTIMIZATION_DOC.len())
            );
            println!(
                "{:<26} {:>7}  full language reference (all topics concatenated)",
                "all",
                fmt_size(total)
            );
            println!();
            for (name, content) in LANGUAGE_DOCS {
                println!("{:<26} {:>7}", name, fmt_size(content.len()));
            }
            0
        }
        Some("short") => {
            print!("{SHORT_DOC}");
            0
        }
        Some("optimization") => {
            print!("{OPTIMIZATION_DOC}");
            0
        }
        Some("all") => {
            println!("# SHORT REFERENCE\n");
            print!("{SHORT_DOC}");
            println!("\n\n---\n# optimization\n");
            print!("{OPTIMIZATION_DOC}");
            for (name, content) in LANGUAGE_DOCS {
                println!("\n\n---\n# {name}\n");
                print!("{content}");
            }
            0
        }
        Some(topic) => match LANGUAGE_DOCS.iter().find(|(name, _)| *name == topic) {
            Some((_, content)) => {
                print!("{content}");
                0
            }
            None => {
                eprintln!("unknown topic: '{topic}'");
                eprintln!("run 'rhai-cli doc' to list all topics");
                1
            }
        },
    }
}
