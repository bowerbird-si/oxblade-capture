//! The `@capture` opener: a target, then parameters that may carry a default.
//!
//! Upstream splits its expression at the first comma and leaves the rest to PHP's parser. The port
//! reads the whole opener itself, because nothing parses it afterwards.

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
            offset: target_offset + (text.len() - target.trim_start().len()),
        });
    }
    let mut parameters: Vec<ClosureParameter> = Vec::new();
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
        let start = offset + (text.len() - trimmed.len());
        let Some((name, after)) = name_of(trimmed) else {
            return Err(ClosureHeaderError {
                message: format!(
                    "`{trimmed}` is not a parameter of `@capture`: write `name` or `name = default`"
                ),
                offset: start,
            });
        };
        if parameters.iter().any(|parameter| parameter.name == name) {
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
        target_offset: target_offset + (text.len() - target.trim_start().len()),
        parameters,
    })
}

/// Splits the opener at the commas that separate the target and the parameters.
fn split(opener: &str) -> Result<Vec<(usize, &str)>, ClosureHeaderError> {
    let bytes = opener.as_bytes();
    let mut parts = Vec::new();
    let mut start = 0;
    let mut depth = 0usize;
    let mut quote = None;
    // The offset of a `|` that opened a closure's parameters and is not closed yet.
    let mut open_bar = None;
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
                b'|' if depth == 0 => {
                    open_bar = if open_bar.is_none() { Some(index) } else { None };
                }
                b',' if depth == 0 => {
                    // A comma inside `|a, b|` would end the default here. A single `|` that is
                    // a bitwise operator has no closing bar after it.
                    if let Some(at) = open_bar
                        && closes_bar(&bytes[index + 1..])
                    {
                        return Err(ClosureHeaderError {
                            message: format!(
                                "{DIRECTIVE} does not take a closure with several parameters as a default: give it one parameter or compute the value before the block"
                            ),
                            offset: at,
                        });
                    }
                    open_bar = None;
                    parts.push((start, &opener[start..index]));
                    start = index + 1;
                }
                _ => {}
            }
        }
        index += 1;
    }
    parts.push((start, &opener[start..]));
    Ok(parts)
}

/// Whether the rest of an opener holds another `|` outside quotes and brackets.
fn closes_bar(rest: &[u8]) -> bool {
    let mut depth = 0usize;
    let mut quote = None;
    let mut index = 0;
    while let Some(&byte) = rest.get(index) {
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
                b'|' if depth == 0 => return true,
                _ => {}
            }
        }
        index += 1;
    }
    false
}

/// Whether `text` is a name: ASCII letters, digits or `_`, not starting with a digit.
fn is_name(text: &str) -> bool {
    let bytes = text.as_bytes();
    !bytes.is_empty()
        && !bytes[0].is_ascii_digit()
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
}

/// Splits `name = default` or `name` into the name and the text that follows it.
fn name_of(text: &str) -> Option<(&str, &str)> {
    let end = text
        .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .unwrap_or(text.len());
    let (name, after) = text.split_at(end);
    (is_name(name) && !name.is_empty()).then_some((name, after.trim_start()))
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
    fn rejects_a_closure_with_several_parameters_as_a_default() {
        let error = parse("f, a = |x, y| x + y").unwrap_err();
        assert_eq!(error.offset, 7);
        assert!(error.message.contains("closure"), "{error}");
        // One parameter, none, and a bitwise `|` are fine.
        assert!(parse("f, a = |x| x + 1").is_ok());
        assert!(parse("f, a = || 1").is_ok());
        assert!(parse("f, a = x | y, b").is_ok());
    }
}
