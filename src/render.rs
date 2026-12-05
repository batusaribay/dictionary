use std::borrow::Cow;

use crate::theme::{Role, Theme};
use crate::wordnet::{Lookup, Relation};

pub const DEFAULT_EXAMPLE_LIMIT: usize = 2;

pub struct RenderOptions {
    pub limit: Option<usize>,
    pub width: usize,
    pub theme: Theme,
}

impl RenderOptions {
    pub fn new(limit: Option<usize>, theme: Theme) -> Self {
        Self {
            limit,
            width: terminal_width().clamp(20, 100),
            theme,
        }
    }
}

pub fn render_lookup(lookup: &Lookup, options: &RenderOptions) -> String {
    if !lookup.found {
        return render_not_found(lookup, options.theme);
    }

    let head = lookup.matched.as_deref().unwrap_or(&lookup.query);
    let mut output = String::new();
    output.push_str(&options.theme.paint(Role::Heading, head));

    if let Some(from) = &lookup.resolved_from {
        output.push_str("  ");
        output.push_str(&options.theme.paint(Role::Muted, &format!("(from {from})")));
    }
    output.push('\n');

    let mut first_group = true;
    for group in &lookup.groups {
        if !first_group {
            output.push('\n');
        }
        first_group = false;

        output.push_str("  ");
        output.push_str(&options.theme.paint(Role::Muted, group.part_of_speech));
        output.push('\n');

        let shown = match options.limit {
            Some(limit) => group.senses.len().min(limit.max(1)),
            None => group.senses.len(),
        };

        for (index, sense) in group.senses.iter().take(shown).enumerate() {
            render_sense(
                &mut output,
                index + 1,
                &sense.definition,
                &sense.examples,
                &sense.synonyms,
                &sense.relations,
                options,
            );
        }

        if shown < group.senses.len() {
            let omitted = group.senses.len() - shown;
            output.push_str("      ");
            output.push_str(&options.theme.paint(
                Role::Muted,
                &format!(
                    "… {omitted} more {} sense{}",
                    group.part_of_speech,
                    if omitted == 1 { "" } else { "s" }
                ),
            ));
            output.push('\n');
        }
    }

    output
}

fn render_sense(
    output: &mut String,
    number: usize,
    definition: &str,
    examples: &[String],
    synonyms: &[String],
    relations: &[Relation],
    options: &RenderOptions,
) {
    let number = format!("{number}.");
    let hanging = 4 + number.len() + 1;
    let available = if options.width == 0 {
        0
    } else {
        options.width.saturating_sub(hanging).max(20)
    };

    for (line_index, line) in wrap_lines(definition, available).iter().enumerate() {
        if line_index == 0 {
            output.push_str("    ");
            output.push_str(&options.theme.paint(Role::Bold, &number));
            output.push(' ');
        } else {
            output.push_str(&" ".repeat(hanging));
        }
        output.push_str(line);
        output.push('\n');
    }

    let example_limit = if options.limit.is_none() {
        usize::MAX
    } else {
        DEFAULT_EXAMPLE_LIMIT
    };
    for example in examples.iter().take(example_limit) {
        push_wrapped(
            output,
            &format!("“{example}”"),
            6,
            options.width,
            options.theme,
            Role::Muted,
        );
    }

    if !synonyms.is_empty() {
        push_labeled(
            output,
            "synonyms: ",
            &synonyms.join(", "),
            6,
            options.width,
            options.theme,
        );
    }

    for relation in relations {
        let shown = relation.words.len().min(12);
        let mut text = relation.words[..shown].join(", ");
        if relation.words.len() > shown {
            text.push_str(&format!(" (+{} more)", relation.words.len() - shown));
        }
        let label = format!("{}: ", relation.kind);
        push_labeled(output, &label, &text, 6, options.width, options.theme);
    }
}

fn push_labeled(
    output: &mut String,
    label: &str,
    text: &str,
    indent: usize,
    width: usize,
    theme: Theme,
) {
    let available = if width == 0 {
        0
    } else {
        width.saturating_sub(indent + label.len()).max(20)
    };
    for (line_index, line) in wrap_lines(text, available).iter().enumerate() {
        if line_index == 0 {
            output.push_str(&" ".repeat(indent));
            output.push_str(&theme.paint(Role::Muted, label));
        } else {
            output.push_str(&" ".repeat(indent + label.len()));
        }
        output.push_str(line);
        output.push('\n');
    }
}

fn push_wrapped(
    output: &mut String,
    text: &str,
    indent: usize,
    width: usize,
    theme: Theme,
    role: Role,
) {
    let available = if width == 0 {
        0
    } else {
        width.saturating_sub(indent).max(20)
    };
    for line in wrap_lines(text, available) {
        output.push_str(&" ".repeat(indent));
        output.push_str(&theme.paint(role, &line));
        output.push('\n');
    }
}

fn render_not_found(lookup: &Lookup, theme: Theme) -> String {
    let query = lookup.query.trim();
    let query = if query.is_empty() { "(nothing)" } else { query };
    let query: String = query
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect();

    let mut output = String::new();
    output.push_str("No entry for ");
    output.push_str(&theme.paint(Role::Bold, &format!("“{query}”")));
    output.push_str(".\n");

    if !lookup.suggestions.is_empty() {
        output.push('\n');
        output.push_str("  ");
        output.push_str(&theme.paint(
            Role::Muted,
            &format!("Did you mean: {}", lookup.suggestions.join(", ")),
        ));
        output.push('\n');
    }

    output
}

/// Wrap prose unless the width is zero, which disables wrapping.
fn wrap_lines(text: &str, width: usize) -> Vec<Cow<'_, str>> {
    if width == 0 {
        text.split('\n').map(Cow::Borrowed).collect()
    } else {
        textwrap::wrap(text, width)
    }
}

pub fn terminal_width() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|columns| columns.parse::<usize>().ok())
        .filter(|columns| *columns >= 20)
        .or_else(|| terminal_size::terminal_size().map(|(width, _)| usize::from(width.0)))
        .unwrap_or(90)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wordnet::{PosGroup, Sense};

    fn sample_lookup() -> Lookup {
        Lookup {
            query: "test".to_string(),
            found: true,
            matched: Some("test".to_string()),
            resolved_from: None,
            groups: vec![PosGroup {
                part_of_speech: "noun",
                senses: vec![
                    Sense {
                        definition: "a procedure intended to establish the quality, performance, or reliability of something".to_string(),
                        examples: vec!["the test was successful".to_string()],
                        synonyms: vec!["trial".to_string(), "check".to_string()],
                        relations: Vec::new(),
                    },
                    Sense {
                        definition: "a short written or spoken examination".to_string(),
                        examples: Vec::new(),
                        synonyms: Vec::new(),
                        relations: Vec::new(),
                    },
                ],
            }],
            suggestions: Vec::new(),
        }
    }

    #[test]
    fn renders_plain_text_definitions() {
        let options = RenderOptions {
            limit: Some(1),
            width: 60,
            theme: Theme::plain(),
        };
        let rendered = render_lookup(&sample_lookup(), &options);
        assert!(rendered.starts_with("test\n  noun\n    1. a procedure"));
        assert!(rendered.contains("“the test was successful”"));
        assert!(rendered.contains("synonyms: trial, check"));
        assert!(rendered.contains("1 more noun sense"));
        assert!(!rendered.contains("\x1b["));
    }

    #[test]
    fn zero_width_disables_wrapping() {
        let options = RenderOptions {
            limit: Some(1),
            width: 0,
            theme: Theme::plain(),
        };
        let rendered = render_lookup(&sample_lookup(), &options);
        assert!(rendered.contains(
            "    1. a procedure intended to establish the quality, performance, or reliability of something\n"
        ));
    }

    #[test]
    fn renders_semantic_roles_on_the_terminal_palette() {
        let options = RenderOptions {
            limit: Some(1),
            width: 60,
            theme: Theme::always(),
        };
        let rendered = render_lookup(&sample_lookup(), &options);
        assert!(rendered.contains("\x1b[1;36mtest\x1b[0m"));
        assert!(rendered.contains("\x1b[2mnoun\x1b[0m"));
        assert!(rendered.contains("\x1b[1m1.\x1b[0m"));
    }

    #[test]
    fn renders_not_found_with_suggestions() {
        let lookup = Lookup {
            query: "serendipitty".to_string(),
            found: false,
            matched: None,
            resolved_from: None,
            groups: Vec::new(),
            suggestions: vec!["serendipity".to_string()],
        };
        let options = RenderOptions {
            limit: None,
            width: 80,
            theme: Theme::plain(),
        };
        let rendered = render_lookup(&lookup, &options);
        assert!(rendered.contains("No entry for “serendipitty”."));
        assert!(rendered.contains("Did you mean: serendipity"));
    }

    #[test]
    fn strips_terminal_controls_from_missing_queries() {
        let lookup = Lookup {
            query: "missing\u{1b}[31m\nword".to_string(),
            found: false,
            matched: None,
            resolved_from: None,
            groups: Vec::new(),
            suggestions: Vec::new(),
        };
        let options = RenderOptions {
            limit: None,
            width: 80,
            theme: Theme::plain(),
        };
        let rendered = render_lookup(&lookup, &options);
        assert!(!rendered.contains('\u{1b}'));
        assert!(rendered.contains("No entry for “missing [31m word”."));
    }

    #[test]
    fn renders_synonyms_and_relations() {
        let lookup = Lookup {
            query: "able".to_string(),
            found: true,
            matched: Some("able".to_string()),
            resolved_from: None,
            groups: vec![PosGroup {
                part_of_speech: "adjective",
                senses: vec![Sense {
                    definition: "having the necessary means".to_string(),
                    examples: Vec::new(),
                    synonyms: vec!["capable".to_string()],
                    relations: vec![Relation {
                        kind: "antonyms",
                        words: vec!["unable".to_string()],
                    }],
                }],
            }],
            suggestions: Vec::new(),
        };
        let options = RenderOptions {
            limit: None,
            width: 80,
            theme: Theme::plain(),
        };
        let rendered = render_lookup(&lookup, &options);
        assert!(rendered.contains("synonyms: capable"));
        assert!(rendered.contains("antonyms: unable"));
    }

    #[test]
    fn caps_long_relation_lists() {
        let lookup = Lookup {
            query: "entity".to_string(),
            found: true,
            matched: Some("entity".to_string()),
            resolved_from: None,
            groups: vec![PosGroup {
                part_of_speech: "noun",
                senses: vec![Sense {
                    definition: "something that exists".to_string(),
                    examples: Vec::new(),
                    synonyms: Vec::new(),
                    relations: vec![Relation {
                        kind: "hyponyms",
                        words: (0..20).map(|index| format!("word{index}")).collect(),
                    }],
                }],
            }],
            suggestions: Vec::new(),
        };
        let options = RenderOptions {
            limit: None,
            width: 80,
            theme: Theme::plain(),
        };
        let rendered = render_lookup(&lookup, &options);
        assert!(rendered.contains("word11"));
        assert!(rendered.contains("(+8 more)"));
        assert!(!rendered.contains("word12"));
    }
}
