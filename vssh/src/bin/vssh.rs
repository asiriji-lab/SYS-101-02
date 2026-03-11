use nix::libc;
use nix::sys::wait::waitpid;
use nix::unistd::{close, dup2, execvp, fork, pipe, ForkResult};
use std::env;
use std::ffi::CString;
use std::fs::File;
use std::io::{self, Write};
use std::os::unix::io::{IntoRawFd, RawFd};
use std::process;

#[derive(Debug)]
struct ParsedCommand {
    background: bool,
    input_file: Option<String>,
    output_file: Option<String>,
    pipeline: Vec<Vec<String>>,
}

fn parse_command(input: &str) -> ParsedCommand {
    let mut background = false;
    let mut input_file = None;
    let mut output_file = None;

    let mut input = input.trim();

    if input.ends_with('&') {
        background = true;
        input = input[..input.len() - 1].trim();
    }

    let stages: Vec<&str> = input.split('|').map(|s| s.trim()).collect();
    let mut pipeline = Vec::new();

    for (i, stage_str) in stages.iter().enumerate() {
        let mut parts: Vec<String> = stage_str.split_whitespace().map(|s| s.to_string()).collect();

        if i == 0 {
            // Check for input redirection in first command
            if let Some(pos) = parts.iter().position(|s| s == "<") {
                if pos + 1 < parts.len() {
                    input_file = Some(parts[pos + 1].clone());
                    parts.remove(pos + 1);
                    parts.remove(pos);
                }
            } else {
                // Also handle "<filename" (no space)
                let mut found_idx = None;
                for j in 0..parts.len() {
                    if parts[j].starts_with('<') {
                        if parts[j].len() > 1 {
                            input_file = Some(parts[j][1..].to_string());
                            found_idx = Some(j);
                        }
                        break;
                    }
                }
                if let Some(j) = found_idx {
                    parts.remove(j);
                }
            }
        }

        if i == stages.len() - 1 {
            // Check for output redirection in last command
            if let Some(pos) = parts.iter().position(|s| s == ">") {
                if pos + 1 < parts.len() {
                    output_file = Some(parts[pos + 1].clone());
                    parts.remove(pos + 1);
                    parts.remove(pos);
                }
            } else {
                // Also handle ">filename" (no space)
                let mut found_idx = None;
                for j in 0..parts.len() {
                    if parts[j].starts_with('>') {
                        if parts[j].len() > 1 {
                            output_file = Some(parts[j][1..].to_string());
                            found_idx = Some(j);
                        }
                        break;
                    }
                }
                if let Some(j) = found_idx {
                    parts.remove(j);
                }
            }
        }

        if !parts.is_empty() {
            pipeline.push(parts);
        }
    }

    ParsedCommand {
        background,
        input_file,
        output_file,
        pipeline,
    }
}

fn externalize(command_args: &[String]) -> Vec<CString> {
    command_args
        .iter()
        .map(|s| CString::new(s.as_str()).unwrap_or_else(|_| CString::new("").unwrap()))
        .collect()
}

fn execute_command(parsed: &ParsedCommand) -> anyhow::Result<()> {
    if parsed.pipeline.is_empty() {
        return Ok(());
    }

    let mut prev_read_fd: Option<RawFd> = None;

    // Handle input redirection for the first command
    if let Some(ref in_file) = parsed.input_file {
        match File::open(in_file) {
            Ok(file) => {
                prev_read_fd = Some(file.into_raw_fd());
            }
            Err(e) => {
                eprintln!("{}: {}", in_file, e);
                return Ok(());
            }
        }
    }

    let mut final_out_fd: Option<RawFd> = None;
    if let Some(ref out_file) = parsed.output_file {
        match File::create(out_file) {
            Ok(file) => {
                final_out_fd = Some(file.into_raw_fd());
            }
            Err(e) => {
                eprintln!("{}: {}", out_file, e);
                if let Some(fd) = prev_read_fd {
                    let _ = close(fd);
                }
                return Ok(());
            }
        }
    }

    let mut children = Vec::new();
    let num_stages = parsed.pipeline.len();

    for (i, stage) in parsed.pipeline.iter().enumerate() {
        let is_last = i == num_stages - 1;
        let mut pipe_fds: Option<(RawFd, RawFd)> = None;

        if !is_last {
            match pipe() {
                Ok((r, w)) => {
                    pipe_fds = Some((r.into_raw_fd(), w.into_raw_fd()));
                }
                Err(e) => {
                    eprintln!("pipe failed: {}", e);
                    break;
                }
            }
        }

        match unsafe { fork() } {
            Ok(ForkResult::Child) => {
                // Input redirection
                if let Some(fd) = prev_read_fd {
                    if let Err(e) = dup2(fd, libc::STDIN_FILENO) {
                        eprintln!("dup2 stdin failed: {}", e);
                        process::exit(1);
                    }
                    let _ = close(fd);
                }

                // Output redirection
                if let Some((_r, w)) = pipe_fds {
                    if let Err(e) = dup2(w, libc::STDOUT_FILENO) {
                        eprintln!("dup2 stdout pipe failed: {}", e);
                        process::exit(1);
                    }
                    let _ = close(w);
                    let _ = close(_r);
                } else if let Some(fd) = final_out_fd {
                    if let Err(e) = dup2(fd, libc::STDOUT_FILENO) {
                        eprintln!("dup2 stdout file failed: {}", e);
                        process::exit(1);
                    }
                    let _ = close(fd);
                }

                let c_args = externalize(stage);
                if c_args.is_empty() {
                    process::exit(0);
                }

                let _ = execvp(&c_args[0], &c_args);
                eprintln!("{}: command not found", stage[0]);
                process::exit(1);
            }
            Ok(ForkResult::Parent { child }) => {
                children.push(child);

                if let Some(fd) = prev_read_fd {
                    let _ = close(fd);
                }

                if let Some((r, w)) = pipe_fds {
                    prev_read_fd = Some(r);
                    let _ = close(w);
                } else {
                    prev_read_fd = None;
                }
            }
            Err(e) => {
                eprintln!("fork failed: {}", e);
                break;
            }
        }
    }

    if let Some(fd) = prev_read_fd {
        let _ = close(fd);
    }
    if let Some(fd) = final_out_fd {
        let _ = close(fd);
    }

    if parsed.background {
        if let Some(child) = children.last() {
            println!("Starting background process {}", child);
        }
    } else {
        for child in children {
            let _ = waitpid(child, None);
        }
    }

    Ok(())
}

fn main() -> anyhow::Result<()> {
    loop {
        let current_dir = env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        print!("{}$ ", current_dir.display());
        io::stdout().flush()?;

        let mut input = String::new();
        if io::stdin().read_line(&mut input)? == 0 {
            break;
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        let parsed = parse_command(input);
        if parsed.pipeline.is_empty() {
            continue;
        }

        let cmd = &parsed.pipeline[0][0];
        if cmd == "exit" {
            break;
        } else if cmd == "cd" {
            let target = if parsed.pipeline[0].len() > 1 {
                &parsed.pipeline[0][1]
            } else {
                "~"
            };

            let path = if target == "~" {
                env::var("HOME").unwrap_or_else(|_| ".".to_string())
            } else {
                target.to_string()
            };

            if let Err(e) = env::set_current_dir(&path) {
                eprintln!("cd: {}: {}", path, e);
            }
        } else {
            if let Err(e) = execute_command(&parsed) {
                eprintln!("vssh error: {}", e);
            }
        }
    }
    Ok(())
}
