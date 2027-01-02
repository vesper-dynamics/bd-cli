//! Validate data boundaries and layered typed configuration.
use bd_cli::{
    Column, ColumnKind, Format, Records,
    clap::{Arg, ArgAction, Command, value_parser},
    with_defaults,
};
use serde_json::json;

#[test]
fn formats_project_only_requested_fields() {
    let records = Records {
        columns: &[Column {
            key: "name",
            kind: ColumnKind::String,
            description: "title",
            sensitive: false,
            nullable: false,
        }],
        raw: "name",
    };
    let rows = [json!({"name":"a,\"b\"","unknown":"private"})];
    assert_eq!(
        records.render(&rows, Format::Csv).unwrap(),
        "\"name\"\n\"a,\"\"b\"\"\"\n"
    );
    for format in [
        Format::Json,
        Format::JsonLines,
        Format::Raw,
        Format::Table,
        Format::Tsv,
    ] {
        assert!(!records.render(&rows, format).unwrap().contains("private"));
    }
    assert!(records.render(&[json!({"name":1})], Format::Plain).is_err());
}

#[test]
fn typed_defaults_and_required_repeated_paths() {
    let app = Command::new("sample")
        .arg(Arg::new("count").short('n').value_parser(value_parser!(u8)))
        .arg(Arg::new("path").action(ArgAction::Append).required(true));
    let cmd = with_defaults(app, &json!({"count":3})).unwrap();
    let args = cmd
        .clone()
        .try_get_matches_from(["sample", "a", "b"])
        .unwrap();
    assert_eq!(args.get_one::<u8>("count"), Some(&3));
    assert_eq!(args.get_many::<String>("path").unwrap().len(), 2);
    assert_eq!(
        cmd.try_get_matches_from(["sample", "-n", "4", "x"])
            .unwrap()
            .get_one::<u8>("count"),
        Some(&4)
    );
}

#[test]
fn catalog_matches_formats_and_interactive_policy() {
    use bd_cli::{Catalog, Operation, Policy, Program};
    let program = Program {
        name: "demo",
        about: "examples",
        version: "1",
        operations: &[
            Operation {
                name: "list",
                about: "List",
                effect: "read",
                options: &[],
            },
            Operation {
                name: "watch",
                about: "Watch",
                effect: "read",
                options: &[],
            },
        ],
    };
    let catalog = Catalog {
        contract: program.with_policies(&[Policy {
            operation: "watch",
            interactive: true,
            switches: &[],
            ranges: &[],
        }]),
        records: &Records {
            columns: &[Column {
                key: "name",
                kind: ColumnKind::String,
                nullable: false,
                sensitive: false,
                description: "display name",
            }],
            raw: "name",
        },
        examples: &["demo list"],
    };
    assert_eq!(catalog.complete(None, None, "--sch"), ["--schema"]);
    assert_eq!(
        catalog.complete(Some("list"), Some("format"), "js"),
        ["json", "jsonl"]
    );
    assert!(
        catalog
            .complete(Some("watch"), Some("format"), "")
            .is_empty()
    );
    assert_eq!(catalog.complete(None, Some("completions"), "f"), ["fish"]);
    assert!(catalog.parse(["demo", "--schema", "watch"]).is_err());
    assert!(catalog.parse(["demo", "--completions", "unknown"]).is_err());
}
