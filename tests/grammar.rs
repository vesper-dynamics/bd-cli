//! Check that introspection stays aligned with the actual parser.
use bd_cli::{Action, Format, Operation, OptionSpec, Program};

const EXAMPLE: Program = Program {
    name: "sample",
    version: "1",
    about: "sample tool",
    operations: &[Operation {
        name: "list",
        about: "show entries",
        effect: "read",
        options: &[OptionSpec {
            name: "sort",
            help: "order",
            choices: &["name", "size"],
            default: Some("name"),
        }],
    }],
};

#[test]
fn discovery_and_help_never_dispatch() {
    for flag in ["--help", "--version", "--describe"] {
        assert!(matches!(
            EXAMPLE.parse(["sample", flag]),
            Ok(Action::Display(_))
        ));
    }
    assert_eq!(
        EXAMPLE.describe()["operations"][0]["options"][0]["default"],
        "name"
    );
}

#[test]
fn flags_are_validated_before_dispatch() {
    for argv in [
        vec!["sample", "--format", "json", "list"],
        vec!["sample", "list", "--format", "json"],
    ] {
        let Action::Run(req) = EXAMPLE.parse(argv).unwrap() else {
            panic!("missing operation")
        };
        assert_eq!(req.format, Format::Json);
        assert_eq!(req.values["sort"], "name");
    }
    for argv in [
        vec!["sample"],
        vec!["sample", "list", "--sort", "unknown"],
        vec!["sample", "--describe", "list"],
        vec!["sample", "list", "--oops"],
    ] {
        assert!(EXAMPLE.parse(argv).is_err());
    }
}

#[test]
fn policies_drive_validation_discovery_and_literal_completion() {
    use bd_cli::{Policy, Range, Switch};
    let app = Program {
        name: "demo",
        about: "demo",
        version: "1",
        operations: &[Operation {
            name: "watch",
            about: "live",
            effect: "read",
            options: &[OptionSpec {
                name: "rate",
                help: "rate",
                default: Some("2"),
                choices: &[],
            }],
        }],
    };
    let contract = app.with_policies(&[Policy {
        operation: "watch",
        interactive: true,
        ranges: &[Range {
            name: "rate",
            min: 1,
            max: 10,
        }],
        switches: &[Switch {
            name: "paused",
            help: "pause",
        }],
    }]);
    assert_eq!(
        contract.describe()["operations"][0]["options"][0]["range"]["max"],
        10
    );
    assert_eq!(contract.complete(Some("watch"), None, "--p"), ["--paused"]);
    for args in [
        vec!["demo", "watch", "--rate", "0"],
        vec!["demo", "watch", "--rate", "11"],
        vec!["demo", "--format", "json", "watch"],
        vec!["demo", "watch", "--format", "plain"],
        vec!["demo", "watch", "--paused", "--paused"],
    ] {
        assert!(contract.parse(args).is_err());
    }
    let Action::Run(req) = contract
        .parse(["demo", "watch", "--paused", "--rate", "10"])
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(req.values["paused"], "true");
}

#[test]
fn invalid_declarations_cannot_dispatch() {
    const REPEATED: &[Operation] = &[EXAMPLE.operations[0], EXAMPLE.operations[0]];
    let duplicate = Program {
        operations: REPEATED,
        ..EXAMPLE
    };
    assert!(duplicate.parse(["sample", "list"]).is_err());
    assert!(
        EXAMPLE
            .parse(["sample", "--format", "plain", "list", "--format", "json"])
            .is_err()
    );
    let contract = EXAMPLE.with_policies(&[]);
    assert_eq!(contract.complete(Some("list"), Some("sort"), "s"), ["size"]);
}

#[test]
fn typed_geometry_is_jointly_checked() {
    let mut req = bd_cli::Request {
        operation: "preview".into(),
        format: Format::Plain,
        values: [("w", "500".into()), ("h", "160".into())].into(),
    };
    assert_eq!(req.dimensions("w", "h", 80000).unwrap(), (500, 160));
    assert!(req.dimensions("w", "h", 79999).is_err());
    req.values.insert("w", usize::MAX.to_string());
    assert!(req.dimensions("w", "h", usize::MAX).is_err());
}

#[test]
fn completion_words_roundtrip_as_one_literal() {
    use bd_cli::Shell;
    for (name, flags, dialect) in [
        ("bash", &["--noprofile", "--norc"][..], Shell::Bourne),
        ("zsh", &["-f"][..], Shell::Bourne),
        ("fish", &["--no-config"][..], Shell::Fish),
    ] {
        assert!(dialect.quote("bad\nvalue").is_err());
        for word in ["", "two words", "don't", "trailing\\", "猫 '$HOME' * ; #"] {
            let script = format!("printf '<%s>' {}", dialect.quote(word).unwrap());
            let out = std::process::Command::new(name)
                .args(flags)
                .arg("-c")
                .arg(script)
                .env_clear()
                .env("LANG", "C.UTF-8")
                .env("HOME", "/nonexistent")
                .output();
            if let Err(e) = &out
                && e.kind() == std::io::ErrorKind::NotFound
            {
                break;
            }
            let out = out.unwrap();
            assert!(out.status.success(), "{name} {:?}", out.stderr);
            assert_eq!(out.stdout, format!("<{word}>").as_bytes(), "{name}");
        }
    }
}
