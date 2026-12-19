use crate::kuu_env::env::get_env_value;

pub fn echo(args: &[String]) {
    let output = args
        .iter()
        .map(|arg| expand_variables(arg))
        .collect::<Vec<_>>()
        .join(" ");
    println!("{output}");
}

fn expand_variables(input: &str) -> String {
    let mut output = String::new();
    let mut chars = input.chars().peekable();

    while let Some(character) = chars.next() {
        if character != '$' {
            output.push(character);
            continue;
        }

        if chars.peek() == Some(&'$') {
            chars.next();
            output.push_str(&std::process::id().to_string());
            continue;
        }

        let mut name = String::new();
        while let Some(&next) = chars.peek() {
            if next.is_ascii_alphanumeric() || next == '_' {
                name.push(next);
                chars.next();
            } else {
                break;
            }
        }

        if name.is_empty() {
            output.push('$');
        } else if let Some(value) = get_env_value(&name) {
            output.push_str(&value);
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::expand_variables;
    use crate::kuu_env::env::get_env_value;

    #[test]
    fn expands_environment_variables() {
        let expected = get_env_value("PATH").unwrap();
        assert_eq!(expand_variables("$PATH"), expected);
    }

    #[test]
    fn expands_process_id_and_leaves_unknown_variables_empty() {
        assert_eq!(
            expand_variables("pid=$$"),
            format!("pid={}", std::process::id())
        );
        assert_eq!(expand_variables("$KUU_ECHO_MISSING_VARIABLE"), "");
    }
}
