pub mod expand;

#[derive(Debug, Clone, PartialEq)]
pub enum Redirection {
    Input(String),
    Output(String),
    Append(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CommandNode {
    pub args: Vec<String>,
    pub redirections: Vec<Redirection>,
}

impl CommandNode {
    pub fn new() -> Self {
        Self {
            args: Vec::new(),
            redirections: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pipeline {
    pub commands: Vec<CommandNode>,
    pub background: bool,
}

pub fn parse_line(line: &str) -> Option<Pipeline> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }

    let mut background = false;
    let mut parse_line = line.to_string();
    if parse_line.ends_with('&') {
        background = true;
        parse_line.pop();
        parse_line = parse_line.trim().to_string();
    }

    let tokens = tokenize(&parse_line);
    if tokens.is_empty() {
        return None;
    }

    Some(Pipeline {
        commands: build_pipeline(tokens),
        background,
    })
}

fn tokenize(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current_token = String::new();
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut escaped = false;

    for c in line.chars() {
        if escaped {
            current_token.push(c);
            escaped = false;
            continue;
        }

        match c {
            '\\' if !in_single_quote => {
                escaped = true;
            }
            '\'' if !in_double_quote => {
                in_single_quote = !in_single_quote;
            }
            '"' if !in_single_quote => {
                in_double_quote = !in_double_quote;
            }
            ' ' | '\t' if !in_single_quote && !in_double_quote => {
                if !current_token.is_empty() {
                    tokens.push(current_token.clone());
                    current_token.clear();
                }
            }
            '|' | '<' | '>' if !in_single_quote && !in_double_quote => {
                if !current_token.is_empty() {
                    tokens.push(current_token.clone());
                    current_token.clear();
                }
                tokens.push(c.to_string());
            }
            _ => {
                current_token.push(c);
            }
        }
    }

    if !current_token.is_empty() {
        tokens.push(current_token);
    }

    // Post-process tokens to handle `>>`
    let mut processed_tokens = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i] == ">" && i + 1 < tokens.len() && tokens[i+1] == ">" {
            processed_tokens.push(">>".to_string());
            i += 2;
        } else {
            processed_tokens.push(tokens[i].clone());
            i += 1;
        }
    }

    processed_tokens
}

fn build_pipeline(tokens: Vec<String>) -> Vec<CommandNode> {
    let mut pipeline = Vec::new();
    let mut current_cmd = CommandNode::new();
    let mut i = 0;

    while i < tokens.len() {
        let token = &tokens[i];
        match token.as_str() {
            "|" => {
                pipeline.push(current_cmd);
                current_cmd = CommandNode::new();
                i += 1;
            }
            "<" => {
                if i + 1 < tokens.len() {
                    current_cmd.redirections.push(Redirection::Input(tokens[i + 1].clone()));
                    i += 2;
                } else {
                    i += 1;
                }
            }
            ">" => {
                if i + 1 < tokens.len() {
                    current_cmd.redirections.push(Redirection::Output(tokens[i + 1].clone()));
                    i += 2;
                } else {
                    i += 1;
                }
            }
            ">>" => {
                if i + 1 < tokens.len() {
                    current_cmd.redirections.push(Redirection::Append(tokens[i + 1].clone()));
                    i += 2;
                } else {
                    i += 1;
                }
            }
            _ => {
                current_cmd.args.push(expand::expand_vars(token));
                i += 1;
            }
        }
    }

    if !current_cmd.args.is_empty() || !current_cmd.redirections.is_empty() {
        pipeline.push(current_cmd);
    }

    pipeline
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize() {
        let line = "echo \"hello world\" | grep hello > out.txt";
        let tokens = tokenize(line);
        assert_eq!(tokens, vec!["echo", "hello world", "|", "grep", "hello", ">", "out.txt"]);
    }

    #[test]
    fn test_parse_line() {
        let line = "echo \"hello world\" | grep hello > out.txt &";
        let pipeline = parse_line(line).unwrap();
        assert!(pipeline.background);
        assert_eq!(pipeline.commands.len(), 2);
        assert_eq!(pipeline.commands[0].args, vec!["echo", "hello world"]);
        assert_eq!(pipeline.commands[1].args, vec!["grep", "hello"]);
        assert_eq!(pipeline.commands[1].redirections[0], Redirection::Output("out.txt".to_string()));
    }
}
