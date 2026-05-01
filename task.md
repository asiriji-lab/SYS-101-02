# Assessment 1: Unix Shell

## Installation
If you are using Windows machine, Windows Subsystem for Linux (WSL) is recommended for system call compatibility.

### Rust installation
You can use this command to install rust or follow this instruction from [official rust website](https://rustup.rs/).

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Create new rust project and try run it.

```bash
cargo new vssh
cd vssh
cargo run
```

Occasionally, you may want to have multiple binary files in the same project. To illustrate this, create a new directory called `bin` in `src` directory and move `main.rs` to newly created directory with new name `cmd.rs`.

```bash
mkdir src/bin
mv main.rs src/bin/cmd.rs
```

Edit `cmd.rs` content with this.

```rust
fn main() {
    for arg in std::env::args() {
        println!("{arg}");
    }
}
```

Try run this program.

```bash
cargo run
cargo run --bin cmd 1 2 3
```

Add new program to `src/bin` directory

```bash
touch src/bin/vssh.rs
```

To run this new file, just change the `--bin` to target program

```bash
cargo run --bin vssh
```

---

## Task
Your task is to implement a Very Simple SHell. Submit an archive of the code for the project and a link to your private GitHub repository (accessible by TA).

We should be able to compile and run your submission with `cargo run --bin vssh`.

### [x] Level 1: Forking processes (60 points)
Implement `vssh`, a Very Simple SHell:

[x] 1. Create `src/bin/vssh.rs` in the project.
[x] 2. Displays the current working directory while awaiting user input.
[x] 3. If the user types `exit`, the program ends.
[x] 4. If the user types `cd [dir]`, change current working directory accordingly.
[x] 5. If the user types a blank line, ignore it and display the prompt once again.
[x] 6. Execute any other command the user types by spawning a new process:
   - [x] Be sure to include the `nix` crate in `Cargo.toml` using the following line under `[dependencies]`:
     ```toml
     nix = {version = "0.29.0", features = ["process"]}
     ```
   - [x] Use `fork` to create the child process.
   - [x] Within the child process, use `execvp` to execute the command.
   - [x] Within the parent process, use `waitpid` to wait for the child process to complete.
   - [x] If the line ends with the `&` symbol, the child process should run in the background. That is, your shell should not wait for it to terminate; the command line should immediately return. Your shell should print the PID of the process, so that the user may later manage it as needed. This is typically used for long-running programs that perform a lot of computation.
[x] 7. `vssh` should not panic. Be sure to explicitly handle every possible error.

Here is an example execution of `vssh`:

```text
/home/akkarit/vssh$ cargo run --bin vssh
   Compiling vssh v0.1.0 (/home/akkarit/workspace)
    Finished dev [unoptimized + debuginfo] target(s) in 1.75s
     Running `target/debug/vssh1`
/home/akkarit/vssh$ cd src/bin
/home/akkarit/vssh/src/bin$ grep fn vssh.rs
fn main() {
fn process_next_line() -> anyhow::Result<Status> {
fn run_command(command: &str) -> anyhow::Result<()> {
fn externalize(command: &str) -> Vec<CString> {
/home/akkarit/vssh/src/bin$ cd ..
/home/akkarit/vssh/src$ cd ..
/home/akkarit/vssh$ ls
Cargo.lock  Cargo.toml  src  target
/home/akkarit/vssh$ exit
```

The `execvp` system call requires the command to be formatted as a fixed-size array of c-style strings. The function below will perform this conversion for you:

```rust
fn externalize(command: &str) -> Vec<CString> {
    command.split_whitespace()
        .map(|s| CString::new(s).unwrap())
        .collect()
}
```
If the compiler requests a parameterized type for `execvp`, use `CString`.

### [x] Level 2: I/O redirection to/from files (25 points)
[x] 1. A shell command may be followed by the `<` symbol and a filename. The command’s input should be taken from the designated file. If the file does not exist, the command should abort. This is known as input redirection.
[x] 2. A shell command may also be followed by the `>` symbol and a filename. The command’s output should be stored in the designated file. If the file does not exist, it should be created. This is known as output redirection.
[x] 3. Both options may be combined in a single command. In that case, the input redirection should be first.

### [x] Level 3: Pipelines (15 points)
[x] 1. The line may contain two or more commands connected with the pipe symbol (`|`). If this happens, start a process for each command, setting up pipes to send the output of each left-hand command to the input of the following right-hand command.
[x] 2. The last command in the pipeline may be followed by the `>` symbol and a filename. The command’s output should be stored in the designated file. If the file does not exist, it should be created.
[x] 3. The first command in the pipeline may be followed by the `<` symbol and a filename. The command’s input should be taken from the designated file. If the file does not exist, the command should abort.

#### Example Execution
```text
/home/akkarit/vssh$ ls -l | grep Cargo | sort
-rw-r--r-- 1 akkarit akkarit  262 Feb 12 12:31 Cargo.toml
-rw-r--r-- 1 akkarit akkarit 5264 Feb 12 12:31 Cargo.lock
/home/akkarit/vssh$ ls -l | grep Cargo > output.txt
/home/akkarit/vssh$ cat < output.txt
-rw-r--r-- 1 akkarit akkarit 5264 Feb 12 12:31 Cargo.lock
-rw-r--r-- 1 akkarit akkarit  262 Feb 12 12:31 Cargo.toml
/home/akkarit/vssh$ ls -l
total 16
-rw-r--r-- 1 akkarit akkarit 5264 Feb 12 12:31 Cargo.lock
-rw-r--r-- 1 akkarit akkarit  262 Feb 12 12:31 Cargo.toml
drwxr-xr-x 3 akkarit akkarit 4096 Feb 10 13:21 src
drwxr-xr-x 3 akkarit akkarit 4096 Feb 10 13:21 target
/home/akkarit/vssh$ ls -l &
Starting background process 1871
/home/akkarit/vssh$ total 32
-rw-r--r-- 1 akkarit akkarit 5264 Feb 12 12:31 Cargo.lock
-rw-r--r-- 1 akkarit akkarit  262 Feb 12 12:31 Cargo.toml
drwxr-xr-x 3 akkarit akkarit 4096 Feb 10 13:21 src
drwxr-xr-x 3 akkarit akkarit 4096 Feb 10 13:21 target
cd src
/home/akkarit/vssh/src$ cd bin
/home/akkarit/vssh/src/bin$ 
/home/akkarit/vssh$ cd ../..
/home/akkarit/vssh$ exit
```

---

## Design Hints
Implementing a shell is simplified by separating the parsing of the command line from its execution. I recommend creating a struct to represent the different components of the parsed command line:
- Whether it is a background command.
- Its output file, if redirected.
- Its input file, if redirected.
- A vector of its pipelined commands.

Here is one approach to parsing the command:
1. Check if it ends with an ampersand (`&`). If so, set the background command flag to true, and shave the `&` from the end.
2. Split the string based on the `|` symbol, and place the results into a vector.
3. Be sure to use `.to_string()` to convert them to fully owned objects, not borrowed objects.
4. Check the last element to see if it contains the `>` symbol. If so, put the output filename into your struct, then remove it from the command entry.
5. Check the first element to see if it contains the `<` symbol. If so, put the input filename into your struct, then remove it from the command entry.

Redirecting standard output can make debugging difficult; I recommend using `eprintln!`, which prints to standard error.

Break the execution of the command line into a series of functions:
1. The top-level execution function forks.
   - Parent waits, unless it is a background process.
   - Child calls a function to execute a pipeline.
2. The pipeline execution function:
   - Sets up a variable to track the current output file descriptor.
   - If output has been redirected to a file, open that file and use its file descriptor.
   - Otherwise, set it to `1`, the file descriptor for standard output.
   - Loops through the commands in the pipeline, starting with the last one.
   - The last command waits for input from its predecessor, so it has to start first.
   - The first command in the pipeline is a special case; deal with it after the loop ends.
   - For each command in the loop:
     - Call a pipeline stage function, sending it the current command and current output file descriptor and receiving from it an updated output file descriptor.
   - When the loop is over:
     - Redirect input to be received from a file, if necessary.
     - Redirect output to the current output file descriptor.
     - Execute the first command in the pipeline.
3. The pipeline stage function:
   - Creates a pipe. The pipe will receive data from the current command’s predecessor, and send data to the current command.
   - Uses `fork` to create the child process.
   - In the parent (corresponding to the current command):
     - Close the pipe’s input. It is unnecessary here, as the pipe will receive data from the preceding command.
     - Use `dup2` to redirect the process input to the pipe output.
     - Use `dup2` to redirect the process output to the current output file descriptor.
     - Execute the current command.
   - In the child (corresponding to all commands in the pipeline that precede the current command):
     - Close the pipe’s output. It is unnecessary here, as the pipe will send data to the current command.
     - Return the pipe’s input, so it can receive output from the preceding command in the pipeline.

---

## Acknowledgement
This assignment was adapted from https://hendrix-cs.github.io/csci320/ and https://rust-class.org/pages/ps2.html.