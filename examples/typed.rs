//! Extend the grammar for a deeply nested application with explicit sources.
use bd_cli::clap::{Arg, ArgAction, ArgGroup, Command, value_parser};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let show = Command::new("show")
        .arg(
            Arg::new("id")
                .long("id")
                .short('i')
                .value_parser(value_parser!(u32)),
        )
        .arg(Arg::new("all").long("all").action(ArgAction::SetTrue))
        .group(ArgGroup::new("target").args(["id", "all"]).required(true))
        .arg(Arg::new("tag").long("tag").action(ArgAction::Append))
        .arg(
            Arg::new("limit")
                .long("limit")
                .env("DEMO_LIMIT")
                .value_parser(value_parser!(u16).range(1..=500)),
        );
    let show = bd_cli::defaults(show, &json!({"limit": 50})).map_err(|e| e.0)?;
    let app = Command::new("demo").subcommand(Command::new("records").subcommand(show));
    let args = app.try_get_matches_from([
        "demo", "records", "show", "-i", "7", "--tag", "red", "--tag", "blue", "--limit", "3",
    ])?;
    if let Some(m) = args
        .subcommand_matches("records")
        .and_then(|sub| sub.subcommand_matches("show"))
    {
        assert_eq!(m.get_one::<u32>("id"), Some(&7));
        assert_eq!(m.get_one::<u16>("limit"), Some(&3));
        assert_eq!(m.get_many::<String>("tag").map(Iterator::count), Some(2));
    }
    Ok(())
}
