use crate::parser::{Pipeline, Redirection};
use std::fs::OpenOptions;
use std::process::{Command, Stdio, Child};
use std::sync::mpsc::Sender;
use std::io::{BufRead, BufReader};
use std::thread;
use crate::builtins::execute_builtin;

pub fn execute_pipeline(pipeline: Pipeline, sender: Sender<String>) {
    if pipeline.commands.is_empty() {
        return;
    }

    // Fast path for single builtin
    if pipeline.commands.len() == 1 {
        let cmd = &pipeline.commands[0];
        if !cmd.args.is_empty() {
            let (is_builtin, out) = execute_builtin(&cmd.args[0], &cmd.args);
            if is_builtin {
                if let Some(text) = out {
                    let _ = sender.send(text);
                }
                let _ = sender.send("\u{0}".to_string());
                return;
            }
        }
    }

    let mut children: Vec<Child> = Vec::new();
    let mut prev_stdout = None;
    let n_cmds = pipeline.commands.len();

    let mut final_child_stdout = None;

    for (i, cmd_node) in pipeline.commands.iter().enumerate() {
        if cmd_node.args.is_empty() {
            continue;
        }

        let mut command = Command::new(&cmd_node.args[0]);
        if cmd_node.args.len() > 1 {
            command.args(&cmd_node.args[1..]);
        }

        // Set Stdin
        if let Some(stdin) = prev_stdout.take() {
            command.stdin(stdin);
        } else {
            let mut has_input_redir = false;
            for redir in &cmd_node.redirections {
                if let Redirection::Input(filename) = redir {
                    match OpenOptions::new().read(true).open(filename) {
                        Ok(file) => {
                            command.stdin(Stdio::from(file));
                            has_input_redir = true;
                        }
                        Err(e) => {
                            let _ = sender.send(format!("Failed to open {} for reading: {}\n", filename, e));
                            let _ = sender.send("\u{0}".to_string());
                            return;
                        }
                    }
                }
            }
            if !has_input_redir && i > 0 {
                command.stdin(Stdio::inherit());
            }
        }

        // Set Stdout
        let is_last = i == n_cmds - 1;
        let mut has_output_redir = false;

        for redir in &cmd_node.redirections {
            match redir {
                Redirection::Output(filename) => {
                    match OpenOptions::new().write(true).create(true).truncate(true).open(filename) {
                        Ok(file) => {
                            command.stdout(Stdio::from(file));
                            has_output_redir = true;
                        }
                        Err(e) => {
                            let _ = sender.send(format!("Failed to open {} for writing: {}\n", filename, e));
                            let _ = sender.send("\u{0}".to_string());
                            return;
                        }
                    }
                }
                Redirection::Append(filename) => {
                    match OpenOptions::new().write(true).create(true).append(true).open(filename) {
                        Ok(file) => {
                            command.stdout(Stdio::from(file));
                            has_output_redir = true;
                        }
                        Err(e) => {
                            let _ = sender.send(format!("Failed to open {} for appending: {}\n", filename, e));
                            let _ = sender.send("\u{0}".to_string());
                            return;
                        }
                    }
                }
                _ => {}
            }
        }

        if !has_output_redir {
            command.stdout(Stdio::piped());
        }

        command.stderr(Stdio::piped());

        match command.spawn() {
            Ok(mut child) => {
                if !is_last {
                    if let Some(stdout) = child.stdout.take() {
                        prev_stdout = Some(Stdio::from(stdout));
                    }
                } else if !has_output_redir {
                    final_child_stdout = child.stdout.take();
                }

                if let Some(stderr) = child.stderr.take() {
                    let sender_err = sender.clone();
                    thread::spawn(move || {
                        let reader = BufReader::new(stderr);
                        for line in reader.lines() {
                            if let Ok(l) = line {
                                let _ = sender_err.send(format!("{}\n", l));
                            }
                        }
                    });
                }

                children.push(child);
            }
            Err(e) => {
                let error_msg = if e.kind() == std::io::ErrorKind::PermissionDenied || e.kind() == std::io::ErrorKind::NotFound {
                    format!("{}: {}\n(Note: Native execution might be blocked by sandboxes on mobile unless binary is bundled locally)\n", cmd_node.args[0], e)
                } else {
                    format!("{}: {}\n", cmd_node.args[0], e)
                };
                let _ = sender.send(error_msg);
                let _ = sender.send("\u{0}".to_string());
                return;
            }
        }
    }

    if let Some(stdout) = final_child_stdout {
        let sender_out = sender.clone();
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                if let Ok(l) = line {
                    let _ = sender_out.send(format!("{}\n", l));
                }
            }
        });
    }

    if !pipeline.background {
        thread::spawn(move || {
            for mut child in children {
                let _ = child.wait();
            }
            let _ = sender.send("\u{0}".to_string());
        });
    } else {
        let _ = sender.send("[Background task started]\n".to_string());
        let _ = sender.send("\u{0}".to_string());
    }
}
