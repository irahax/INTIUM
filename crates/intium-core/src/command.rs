//! Shell-free splitting of `ExecStart=`-style command lines.

/// Split a command line into words, honouring quotes and backslash escapes.
///
/// No shell is involved: variables, globs, pipes and redirections are passed
/// through literally.
pub fn split_words(input: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut quote = None;
    let mut characters = input.chars();
    while let Some(character) = characters.next() {
        match character {
            '\\' if quote != Some('\'') => {
                let next = characters.next().ok_or("trailing backslash")?;
                word.push(match next {
                    'n' => '\n',
                    't' => '\t',
                    's' => ' ',
                    '\\' | '"' | '\'' | ' ' => next,
                    other => return Err(format!("unsupported escape '\\{other}'")),
                });
                started = true;
            }
            '"' | '\'' if quote.is_none() => {
                quote = Some(character);
                started = true;
            }
            _ if quote == Some(character) => quote = None,
            _ if quote.is_none() && character.is_ascii_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            _ => {
                word.push(character);
                started = true;
            }
        }
    }
    if quote.is_some() {
        return Err("unterminated quote".to_owned());
    }
    if started {
        words.push(word);
    }
    Ok(words)
}

/// A command ready to be spawned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// Program followed by its arguments.
    pub argv: Vec<String>,
    /// Set by a leading `-`: a failing exit status is not an error.
    pub ignore_failure: bool,
}

/// Parse one `ExecStart=` or `ExecStop=` value.
pub fn parse_command(input: &str) -> Result<Command, String> {
    let trimmed = input.trim();
    let (ignore_failure, rest) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed),
    };
    if rest.starts_with(['@', ':', '+', '!']) {
        return Err("command prefixes other than '-' are not supported".to_owned());
    }
    let mut argv = split_words(rest)?;
    if argv.is_empty() {
        return Err("empty command".to_owned());
    }
    for word in &mut argv {
        // `%%` is a literal percent; other specifiers are not implemented.
        if word.replace("%%", "").contains('%') {
            return Err("'%' specifiers are not supported (write '%%' for a percent)".to_owned());
        }
        *word = word.replace("%%", "%");
    }
    Ok(Command {
        argv,
        ignore_failure,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_quotes_and_escapes() {
        assert_eq!(
            split_words(r#"/bin/sh -c 'echo "a b"' x\ y """#).unwrap(),
            ["/bin/sh", "-c", "echo \"a b\"", "x y", ""]
        );
        assert!(split_words("'open").is_err());
    }

    #[test]
    fn handles_prefixes_and_percent() {
        let command = parse_command("-/bin/date +%%s").unwrap();
        assert!(command.ignore_failure);
        assert_eq!(command.argv, ["/bin/date", "+%s"]);
        assert!(parse_command("+/bin/true").is_err());
        assert!(parse_command("/bin/echo %h").is_err());
    }
}
