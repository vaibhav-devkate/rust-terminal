use std::env;
use std::process;
use std::path::Path;

pub fn execute_builtin(cmd: &str, args: &[String]) -> (bool, Option<String>) {
    match cmd {
        "cd" => {
            let path = if args.len() > 1 {
                &args[1]
            } else {
                "~"
            };
            
            let path_str = if path == "~" {
                match dirs::home_dir() {
                    Some(p) => p.to_string_lossy().into_owned(),
                    None => {
                        return (true, Some("cd: could not find home directory\n".to_string()));
                    }
                }
            } else {
                path.to_string()
            };

            let root = Path::new(&path_str);
            if let Err(e) = env::set_current_dir(&root) {
                return (true, Some(format!("cd: {}: {}\n", path, e)));
            }
            (true, None)
        }
        "pwd" => {
            match env::current_dir() {
                Ok(path) => (true, Some(format!("{}\n", path.display()))),
                Err(e) => (true, Some(format!("pwd: {}\n", e))),
            }
        }
        "echo" => {
            let print_args = if !args.is_empty() && args[0] == "echo" {
                &args[1..]
            } else {
                args
            };
            (true, Some(format!("{}\n", print_args.join(" "))))
        }
        "exit" => {
            let code = if args.len() > 1 {
                args[1].parse::<i32>().unwrap_or(0)
            } else {
                0
            };
            process::exit(code);
        }
        _ => (false, None),
    }
}
