//! The `@capture` opener: a target, then parameters that may carry a default.
//!
//! Upstream splits its expression at the first comma and leaves the rest to PHP's parser. The port
//! reads the whole opener itself, because nothing parses it afterwards.

use std::collections::HashSet;

use oxblade::closures::{ClosureHeader, ClosureHeaderError, ClosureParameter};

/// What [`parse`] returns.
pub(super) type Parsed = Result<ClosureHeader, ClosureHeaderError>;

const DIRECTIVE: &str = "`@capture`";

/// Parses the trimmed text inside `@capture(…)`, as in `hello, name, greeting = 'Hello'`.
pub(super) fn parse(opener: &str) -> Parsed {
    let parts = split(opener)?;
    let mut parts = parts.into_iter();
    let (target_offset, text) = parts.next().unwrap_or((0, ""));
    let target = text.trim();
    if !is_name(target) {
        return Err(ClosureHeaderError {
            message: if target.is_empty() {
                format!("{DIRECTIVE} needs its target, as in `@capture(hello)`")
            } else {
                format!(
                    "{DIRECTIVE} needs a name as its target, and `{target}` is not one. Capture into a name, then build the map or the list with `@let`"
                )
            },
            offset: target_offset + (text.len() - text.trim_start().len()),
        });
    }
    let mut names = HashSet::new();
    let mut parameters = Vec::new();
    let mut rest = parts;
    while let Some((offset, text)) = rest.next() {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            // A trailing comma ends the list; an empty item before it is a mistake.
            if rest.next().is_none() {
                break;
            }
            return Err(ClosureHeaderError {
                message: format!("{DIRECTIVE} has an empty parameter"),
                offset,
            });
        }
        let start = offset + (text.len() - text.trim_start().len());
        let Some((name, after)) = name_of(trimmed) else {
            return Err(ClosureHeaderError {
                message: format!(
                    "`{trimmed}` is not a parameter of `@capture`: write `name` or `name = default`"
                ),
                offset: start,
            });
        };
        if !names.insert(name) {
            return Err(ClosureHeaderError {
                message: format!("{DIRECTIVE} declares the parameter `{name}` twice"),
                offset: start,
            });
        }
        // `after` is the parameter's text from its `=`, without the space before it.
        let after_at = start + trimmed.len() - after.len();
        let default = if after.is_empty() {
            None
        } else if after.starts_with('=') && !after.starts_with("==") && !after.starts_with("=>") {
            let value = &after[1..];
            if value.trim().is_empty() {
                return Err(ClosureHeaderError {
                    message: format!("{DIRECTIVE} gives the parameter `{name}` an empty default"),
                    offset: after_at,
                });
            }
            Some(after_at + (after.len() - value.trim_start().len())..start + trimmed.len())
        } else {
            return Err(ClosureHeaderError {
                message: format!(
                    "`{after}` does not follow a parameter of `@capture`: write `name` or `name = default`"
                ),
                offset: after_at,
            });
        };
        parameters.push(ClosureParameter {
            name: name.to_owned(),
            offset: start,
            default,
        });
    }
    Ok(ClosureHeader {
        target: target.to_owned(),
        target_offset: target_offset + (text.len() - text.trim_start().len()),
        parameters,
    })
}

/// A comma or a bar of the opener that stands outside quotes, comments and brackets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Comma(usize),
    Bar(usize),
}

/// Splits the opener at the commas that separate the target and the parameters.
fn split(opener: &str) -> Result<Vec<(usize, &str)>, ClosureHeaderError> {
    let marks = marks(opener);
    let mut parts = Vec::new();
    let mut start = 0;
    // The offset of a `|` that opened a closure's parameters and is not closed yet.
    let mut open_bar = None;
    for (position, mark) in marks.iter().enumerate() {
        match *mark {
            Mark::Bar(at) => open_bar = open_bar.is_none().then_some(at),
            Mark::Comma(at) => {
                // A comma inside `|a, b|` would end the default here. A single `|` that is a
                // bitwise operator has no closing bar after it.
                if let Some(bar) = open_bar
                    && marks[position + 1..]
                        .iter()
                        .any(|mark| matches!(mark, Mark::Bar(_)))
                {
                    return Err(ClosureHeaderError {
                        message: format!(
                            "{DIRECTIVE} does not take a closure with several parameters as a default: give it one parameter or compute the value before the block"
                        ),
                        offset: bar,
                    });
                }
                open_bar = None;
                parts.push((start, &opener[start..at]));
                start = at + 1;
            }
        }
    }
    parts.push((start, &opener[start..]));
    Ok(parts)
}

/// The commas and the bars of an opener that stand outside quotes, comments and brackets, in
/// order. Quotes, comments and brackets are skipped as the engine skips them.
fn marks(opener: &str) -> Vec<Mark> {
    let bytes = opener.as_bytes();
    let mut marks = Vec::new();
    let mut depth = 0usize;
    let mut quote = None;
    let mut index = 0;
    while let Some(&byte) = bytes.get(index) {
        if let Some(active) = quote {
            if byte == b'\\' {
                index += 1;
            } else if byte == active {
                quote = None;
            }
        } else {
            match byte {
                b'\'' | b'"' => quote = Some(byte),
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth = depth.saturating_sub(1),
                b'/' if bytes.get(index + 1) == Some(&b'/') => {
                    index += bytes[index..]
                        .iter()
                        .position(|byte| matches!(byte, b'\r' | b'\n'))
                        .unwrap_or(bytes.len() - index);
                }
                b'/' if bytes.get(index + 1) == Some(&b'*') => {
                    // A block comment that never closes runs to the end, as in the engine.
                    index = bytes[index + 2..]
                        .windows(2)
                        .position(|window| window == b"*/")
                        .map_or(bytes.len(), |at| index + 2 + at + 2)
                        - 1;
                }
                b'|' if depth == 0 => marks.push(Mark::Bar(index)),
                b',' if depth == 0 => marks.push(Mark::Comma(index)),
                _ => {}
            }
        }
        index += 1;
    }
    marks
}

/// Splits `name = default` or `name` into the name and the text that follows it. A name follows
/// the engine's identifiers: a letter or `_`, then letters, digits or `_`.
fn name_of(text: &str) -> Option<(&str, &str)> {
    let mut characters = text.char_indices();
    let (_, first) = characters.next()?;
    if !is_identifier_start(first) {
        return None;
    }
    let end = characters
        .find_map(|(index, character)| (!is_identifier_continue(character)).then_some(index))
        .unwrap_or(text.len());
    let (name, after) = text.split_at(end);
    Some((name, after.trim_start()))
}

/// Whether `text` is a name and nothing else.
fn is_name(text: &str) -> bool {
    name_of(text).is_some_and(|(_, after)| after.is_empty())
}

fn is_identifier_start(character: char) -> bool {
    character == '_' || character.is_alphabetic()
}

fn is_identifier_continue(character: char) -> bool {
    character == '_' || character.is_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parameter(header: &ClosureHeader, index: usize) -> &ClosureParameter {
        &header.parameters[index]
    }

    #[test]
    fn reads_the_target_and_its_parameters() {
        let header = parse("hello, name, greeting = 'Hello'").unwrap();
        assert_eq!(header.target, "hello");
        assert_eq!(header.target_offset, 0);
        assert_eq!(header.parameters.len(), 2);
        assert_eq!(parameter(&header, 0).name, "name");
        assert_eq!(parameter(&header, 0).default, None);
        assert_eq!(parameter(&header, 1).name, "greeting");
        assert_eq!(parameter(&header, 1).default, Some(24..31));
        assert_eq!(parameter(&header, 1).offset, 13);
        let opener = "hello, name, greeting = 'Hello'";
        assert_eq!(&opener[parameter(&header, 1).default.clone().unwrap()], "'Hello'");
    }

    #[test]
    fn accepts_a_trailing_comma_and_no_parameters() {
        assert_eq!(parse("hello").unwrap().parameters, []);
        assert_eq!(parse(" hello , ").unwrap().target, "hello");
        let header = parse("hello, name,").unwrap();
        assert_eq!(header.parameters.len(), 1);
    }

    #[test]
    fn splits_at_top_level_commas_only() {
        let header = parse(r#"f, a = ['k' => 'v', 'w'], b = g(1, 2), c = "x,y)""#).unwrap();
        assert_eq!(header.parameters.len(), 3);
        assert_eq!(parameter(&header, 0).default, Some(7..24));
        assert_eq!(parameter(&header, 1).default, Some(30..37));
        assert_eq!(parameter(&header, 2).default, Some(43..49));
        let header = parse("f, a = g(1, 2)").unwrap();
        assert_eq!(
            &"f, a = g(1, 2)"[parameter(&header, 0).default.clone().unwrap()],
            "g(1, 2)"
        );
    }

    #[test]
    fn rejects_what_is_not_a_target_or_a_parameter() {
        let error = parse("parts['a'], n").unwrap_err();
        assert_eq!(error.offset, 0);
        assert!(error.message.contains("target"), "{error}");
        let error = parse("").unwrap_err();
        assert!(error.message.contains("target"), "{error}");
        let error = parse("f, , a").unwrap_err();
        assert_eq!(error.offset, 2);
        assert!(error.message.contains("empty parameter"), "{error}");
        let error = parse("f, a, a").unwrap_err();
        assert!(error.message.contains("`a` twice"), "{error}");
        let error = parse("f, a = ").unwrap_err();
        assert!(error.message.contains("empty default"), "{error}");
        let error = parse("f, 1a").unwrap_err();
        assert!(error.message.contains("not a parameter"), "{error}");
        let error = parse("f, a b").unwrap_err();
        assert!(error.message.contains("does not follow a parameter"), "{error}");
    }

    #[test]
    fn checks_many_distinct_parameters_and_reports_the_first_duplicate() {
        use std::fmt::Write as _;

        let mut opener = String::from("f");
        for index in 0..100_000 {
            write!(opener, ", p{index}").unwrap();
        }
        let header = parse(&opener).unwrap();
        assert_eq!(header.parameters.len(), 100_000);
        assert_eq!(header.parameters[99_999].name, "p99999");

        let duplicate_offset = opener.len() + 2;
        opener.push_str(", p0, p99999");
        let error = parse(&opener).unwrap_err();
        assert_eq!(error.offset, duplicate_offset);
        assert_eq!(error.message, "`@capture` declares the parameter `p0` twice");
    }

    #[test]
    fn rejects_a_closure_with_several_parameters_as_a_default() {
        let error = parse("f, a = |x, y| x + y").unwrap_err();
        assert_eq!(error.offset, 7);
        assert!(error.message.contains("closure"), "{error}");
        // One parameter, none, and a bitwise `|` are fine.
        assert!(parse("f, a = |x| x + 1").is_ok());
        assert!(parse("f, a = || 1").is_ok());
        assert!(parse("f, a = x | y, b").is_ok());
    }

    #[test]
    fn offsets_ignore_the_whitespace_after_a_parameter() {
        let opener = "f, n = 123 , other = 0";
        let header = parse(opener).unwrap();
        assert_eq!(parameter(&header, 0).offset, 3);
        assert_eq!(&opener[parameter(&header, 0).default.clone().unwrap()], "123");
        assert_eq!(parameter(&header, 1).offset, 13);
        assert_eq!(&opener[parameter(&header, 1).default.clone().unwrap()], "0");
        let opener = "f, n = 'é'  , other = 0";
        let header = parse(opener).unwrap();
        assert_eq!(&opener[parameter(&header, 0).default.clone().unwrap()], "'é'");
    }

    #[test]
    fn skips_comments_as_the_engine_does() {
        let opener = "f, a = 1/* , note */, b = 2 /* | */";
        let header = parse(opener).unwrap();
        assert_eq!(header.parameters.len(), 2);
        assert_eq!(
            &opener[parameter(&header, 0).default.clone().unwrap()],
            "1/* , note */"
        );
        assert_eq!(
            &opener[parameter(&header, 1).default.clone().unwrap()],
            "2 /* | */"
        );
        let header = parse("f, a = 1 // | ,\n , b = 2").unwrap();
        assert_eq!(header.parameters.len(), 2);
        assert_eq!(parameter(&header, 1).name, "b");
        assert!(parse("f, a = 1//, |").is_ok());
    }

    #[test]
    fn accepts_the_names_the_engine_accepts() {
        let header = parse(" café , prénom , _x").unwrap();
        assert_eq!(header.target, "café");
        assert_eq!(header.target_offset, 1);
        assert_eq!(header.parameters.len(), 2);
        assert_eq!(parameter(&header, 0).name, "prénom");
        assert_eq!(parameter(&header, 1).name, "_x");
    }
}
