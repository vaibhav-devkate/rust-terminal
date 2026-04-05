use std::env;

pub fn expand_vars(input: &str) -> String {
    let mut expanded = String::new();
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '$' {
            let mut var_name = String::new();
            while let Some(&next_c) = chars.peek() {
                if next_c.is_alphanumeric() || next_c == '_' {
                    var_name.push(chars.next().unwrap());
                } else {
                    break;
                }
            }
            if !var_name.is_empty() {
                if let Ok(val) = env::var(&var_name) {
                    expanded.push_str(&val);
                }
            } else {
                expanded.push('$');
            }
        } else if c == '~' && expanded.is_empty() {
            // Expand `~` if it's the first character
            if let Some(home) = dirs::home_dir() {
                // If there's a following path, keep processing it
                expanded.push_str(&home.to_string_lossy());
            } else {
                expanded.push('~');
            }
        } else {
            expanded.push(c);
        }
    }

    expanded
}
