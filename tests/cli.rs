use std::io::Write;
use std::process::{Command, Output, Stdio};

fn dictionary(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dictionary"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("failed to run dictionary")
}

fn dictionary_with_stdin(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_dictionary"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn dictionary");
    child
        .stdin
        .take()
        .expect("missing stdin")
        .write_all(input.as_bytes())
        .expect("failed to write stdin");
    child
        .wait_with_output()
        .expect("failed to wait for dictionary")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn json_limits_output_and_has_no_color() {
    let out = dictionary(&["--json", "--limit", "1", "run"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(!text.contains('\u{1b}'));
    let lookup: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
    assert_eq!(lookup["found"], true);
    for group in lookup["groups"].as_array().expect("groups") {
        assert_eq!(group["senses"].as_array().expect("senses").len(), 1);
        for sense in group["senses"].as_array().expect("senses") {
            assert!(
                sense["examples"]
                    .as_array()
                    .is_none_or(|examples| examples.len() <= 2)
            );
        }
    }
}

#[test]
fn reads_multiple_lookups_from_stdin() {
    let out = dictionary_with_stdin(&["--json", "--limit", "1"], "serendipity\n\nice cream\n");
    assert!(out.status.success());
    let lookups: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    let lookups = lookups.as_array().expect("lookup array");
    assert_eq!(lookups.len(), 2);
    assert_eq!(lookups[0]["query"], "serendipity");
    assert_eq!(lookups[1]["matched"], "ice cream");
}

#[test]
fn missing_queries_cannot_inject_terminal_controls() {
    let out = dictionary(&["missing\u{1b}[31m\nword"]);
    assert_eq!(out.status.code(), Some(1));
    let text = stdout(&out);
    assert!(!text.contains('\u{1b}'));
    assert!(text.contains("No entry for “missing [31m word”."));
}

#[test]
fn help_is_plain_and_successful() {
    let out = dictionary(&["--help"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("Usage: dictionary"));
    assert!(!text.contains('\u{1b}'));
}

#[test]
fn license_includes_wordnet_terms() {
    let out = dictionary(&["--license"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("WordNet Release 3.0"));
}

#[test]
fn rejects_a_zero_limit() {
    let out = dictionary(&["--limit", "0", "run"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("limit must be at least 1"));
}

#[test]
fn speak_rejects_other_output_modes() {
    for args in [
        ["--speak", "--json", "run"],
        ["--speak", "--pager", "run"],
        ["--speak", "--slow", "run"],
    ] {
        let out = dictionary(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn pager_requires_a_terminal() {
    let out = dictionary(&["--pager", "run"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("needs a terminal"));
}

static NEXT_CONFIG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn dictionary_with_config(args: &[&str], contents: &str) -> Output {
    let dir = std::env::temp_dir().join(format!(
        "dictionary-config-test-{}-{}",
        std::process::id(),
        NEXT_CONFIG.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("dictionary")).unwrap();
    std::fs::write(dir.join("dictionary/config.toml"), contents).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_dictionary"))
        .args(args)
        .env("XDG_CONFIG_HOME", &dir)
        .stdin(Stdio::null())
        .output()
        .expect("failed to run dictionary");

    std::fs::remove_dir_all(&dir).unwrap();
    out
}

#[test]
fn config_limit_applies() {
    let out = dictionary_with_config(&["--json", "run"], "limit = 1");
    assert!(out.status.success());
    let lookup: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    for group in lookup["groups"].as_array().expect("groups") {
        assert_eq!(group["senses"].as_array().expect("senses").len(), 1);
    }
}

#[test]
fn flags_override_config_limit() {
    let out = dictionary_with_config(&["--json", "--limit", "3", "run"], "limit = 1");
    assert!(out.status.success());
    let lookup: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    assert!(
        lookup["groups"]
            .as_array()
            .expect("groups")
            .iter()
            .any(|group| group["senses"].as_array().expect("senses").len() == 3)
    );
}

#[test]
fn all_overrides_config_limit() {
    let out = dictionary_with_config(&["--json", "--all", "run"], "limit = 1");
    assert!(out.status.success());
    let lookup: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    assert!(
        lookup["groups"]
            .as_array()
            .expect("groups")
            .iter()
            .any(|group| group["senses"].as_array().expect("senses").len() > 1)
    );
}

#[test]
fn filters_by_part_of_speech() {
    let out = dictionary(&["--json", "--pos", "verb", "run"]);
    assert!(out.status.success());
    let lookup: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    for group in lookup["groups"].as_array().expect("groups") {
        assert_eq!(group["part_of_speech"], "verb");
    }

    let out = dictionary(&["--pos", "nonsense", "run"]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn exact_lookup_skips_inflection() {
    let out = dictionary(&["--exact", "ran"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).contains("No entry"));

    let out = dictionary(&["--exact", "run"]);
    assert!(out.status.success());
}

#[test]
fn suggest_forces_batch_suggestions() {
    let out = dictionary_with_stdin(&["--json", "--suggest"], "serendipitty\nrun\n");
    assert_eq!(out.status.code(), Some(1));
    let lookups: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    let lookups = lookups.as_array().expect("lookup array");
    assert!(
        lookups[0]["suggestions"]
            .as_array()
            .is_some_and(|words| words.iter().any(|word| word == "serendipity"))
    );
    assert!(lookups[1].get("suggestions").is_none());
}

#[test]
fn batch_input_skips_suggestions_by_default() {
    let out = dictionary_with_stdin(&["--json"], "serendipitty\nrun\n");
    assert_eq!(out.status.code(), Some(1));
    let lookups: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    assert!(lookups[0].get("suggestions").is_none());
}

#[test]
fn dash_reads_words_from_stdin() {
    let out = dictionary_with_stdin(&["--json", "-"], "run\n");
    assert!(out.status.success());
    let lookup: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    assert_eq!(lookup["query"], "run");
}

#[test]
fn json_includes_relations() {
    let out = dictionary(&["--json", "--limit", "1", "able"]);
    assert!(out.status.success());
    let lookup: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    assert!(
        lookup["groups"][0]["senses"][0]["relations"]
            .as_array()
            .is_some_and(|relations| relations.iter().any(|relation| {
                relation["kind"] == "antonyms"
                    && relation["words"]
                        .as_array()
                        .is_some_and(|words| words.iter().any(|word| word == "unable"))
            }))
    );
}
