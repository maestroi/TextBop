use textbop_core::{Action, ActionOutput};

use super::SimpleAction;

fn split_words(s: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut prev: Option<char> = None;
    for c in s.chars() {
        if !c.is_alphanumeric() {
            if !cur.is_empty() {
                words.push(cur.to_lowercase());
                cur.clear();
            }
            prev = None;
            continue;
        }
        if let Some(p) = prev {
            if p.is_lowercase() && c.is_uppercase() {
                words.push(cur.to_lowercase());
                cur.clear();
            } else if p.is_uppercase() && c.is_uppercase() && prev.is_some() {
                // keep consecutive uppercase together (acronyms)
            }
        }
        cur.push(c);
        prev = Some(c);
    }
    if !cur.is_empty() {
        words.push(cur.to_lowercase());
    }
    words
}

fn camel(words: &[String]) -> String {
    let mut out = String::new();
    for (i, w) in words.iter().enumerate() {
        if i == 0 {
            out.push_str(w);
        } else {
            let mut chars = w.chars();
            if let Some(c) = chars.next() {
                out.extend(c.to_uppercase());
                out.extend(chars);
            }
        }
    }
    out
}

fn snake(words: &[String]) -> String {
    words.join("_")
}

fn kebab(words: &[String]) -> String {
    words.join("-")
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn actions() -> Vec<Box<dyn Action>> {
    vec![
        Box::new(SimpleAction::new(
            "upper",
            "Uppercase",
            "Convert text to uppercase",
            "text",
            &["case", "upper"],
            |input, _| Ok(ActionOutput::new(input.to_uppercase())),
        )),
        Box::new(SimpleAction::new(
            "lower",
            "Lowercase",
            "Convert text to lowercase",
            "text",
            &["case", "lower"],
            |input, _| Ok(ActionOutput::new(input.to_lowercase())),
        )),
        Box::new(SimpleAction::new(
            "title-case",
            "Title Case",
            "Capitalize each word",
            "text",
            &["case", "title"],
            |input, _| Ok(ActionOutput::new(title_case(input))),
        )),
        Box::new(SimpleAction::new(
            "camel-case",
            "Camel Case",
            "Convert to camelCase",
            "text",
            &["case", "camel"],
            |input, _| Ok(ActionOutput::new(camel(&split_words(input)))),
        )),
        Box::new(SimpleAction::new(
            "snake-case",
            "Snake Case",
            "Convert to snake_case",
            "text",
            &["case", "snake"],
            |input, _| Ok(ActionOutput::new(snake(&split_words(input)))),
        )),
        Box::new(SimpleAction::new(
            "kebab-case",
            "Kebab Case",
            "Convert to kebab-case",
            "text",
            &["case", "kebab", "dash"],
            |input, _| Ok(ActionOutput::new(kebab(&split_words(input)))),
        )),
        Box::new(SimpleAction::new(
            "trim",
            "Trim Whitespace",
            "Trim leading and trailing whitespace",
            "text",
            &["trim", "whitespace"],
            |input, _| Ok(ActionOutput::new(input.trim())),
        )),
        Box::new(SimpleAction::new(
            "remove-empty-lines",
            "Remove Empty Lines",
            "Remove blank lines",
            "text",
            &["lines", "empty"],
            |input, _| {
                let out: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();
                Ok(ActionOutput::new(out.join("\n")))
            },
        )),
        Box::new(SimpleAction::new(
            "remove-duplicate-lines",
            "Remove Duplicate Lines",
            "Remove duplicate lines (keeps first)",
            "text",
            &["lines", "duplicate"],
            |input, _| {
                let mut seen = std::collections::HashSet::new();
                let out: Vec<&str> = input
                    .lines()
                    .filter(|l| seen.insert(l.to_string()))
                    .collect();
                Ok(ActionOutput::new(out.join("\n")))
            },
        )),
        Box::new(SimpleAction::new(
            "sort-lines-asc",
            "Sort Lines Ascending",
            "Sort lines A-Z",
            "text",
            &["lines", "sort"],
            |input, _| {
                let mut lines: Vec<&str> = input.lines().collect();
                lines.sort();
                Ok(ActionOutput::new(lines.join("\n")))
            },
        )),
        Box::new(SimpleAction::new(
            "sort-lines-desc",
            "Sort Lines Descending",
            "Sort lines Z-A",
            "text",
            &["lines", "sort"],
            |input, _| {
                let mut lines: Vec<&str> = input.lines().collect();
                lines.sort_by(|a, b| b.cmp(a));
                Ok(ActionOutput::new(lines.join("\n")))
            },
        )),
        Box::new(SimpleAction::new(
            "reverse-lines",
            "Reverse Lines",
            "Reverse line order",
            "text",
            &["lines", "reverse"],
            |input, _| {
                let mut lines: Vec<&str> = input.lines().collect();
                lines.reverse();
                Ok(ActionOutput::new(lines.join("\n")))
            },
        )),
        Box::new(SimpleAction::new(
            "reverse-text",
            "Reverse Text",
            "Reverse text (Unicode-aware)",
            "text",
            &["reverse"],
            |input, _| Ok(ActionOutput::new(input.chars().rev().collect::<String>())),
        )),
        Box::new(SimpleAction::new(
            "count-stats",
            "Count Stats",
            "Count words, characters, bytes and lines",
            "text",
            &["count", "stats", "statistics"],
            |input, _| {
                let words = input.split_whitespace().count();
                let chars = input.chars().count();
                let bytes = input.len();
                let lines = if input.is_empty() {
                    0
                } else {
                    input.lines().count()
                };
                Ok(ActionOutput::new(format!(
                    "words: {words}\ncharacters: {chars}\nbytes: {bytes}\nlines: {lines}"
                )))
            },
        )),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str, input: &str) -> Result<String, String> {
        let actions = actions();
        let a = actions.iter().find(|a| a.id() == id).unwrap();
        a.run(input, &serde_json::json!({}))
            .map(|o| o.text)
            .map_err(|e| e.message)
    }

    #[test]
    fn case_conversions() {
        assert_eq!(
            run("camel-case", "hello world foo").unwrap(),
            "helloWorldFoo"
        );
        assert_eq!(
            run("snake-case", "helloWorldFoo").unwrap(),
            "hello_world_foo"
        );
        assert_eq!(
            run("kebab-case", "helloWorldFoo").unwrap(),
            "hello-world-foo"
        );
        assert_eq!(run("title-case", "hello world").unwrap(), "Hello World");
    }

    #[test]
    fn line_ops() {
        assert_eq!(run("remove-empty-lines", "a\n\nb\n").unwrap(), "a\nb");
        assert_eq!(run("remove-duplicate-lines", "a\nb\na\n").unwrap(), "a\nb");
        assert_eq!(run("sort-lines-asc", "b\na\n").unwrap(), "a\nb");
        assert_eq!(run("reverse-lines", "a\nb\nc").unwrap(), "c\nb\na");
    }

    #[test]
    fn reverse_text_unicode() {
        assert_eq!(run("reverse-text", "héllo").unwrap(), "olléh");
    }

    #[test]
    fn count_stats() {
        let out = run("count-stats", "hello world\nfoo").unwrap();
        assert!(out.contains("words: 3"));
        assert!(out.contains("lines: 2"));
    }
}
