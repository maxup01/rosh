use std::io::{self, BufRead, Write};
use directory::DirectoryManager;
use parser::Command;
use env::{EnvManager, EnvUpdate, USER_VARIABLE_KEY};

#[cfg(windows)]
use std::{
    ffi::OsString,
    io::ErrorKind,
    process::{self, Stdio},
};

#[cfg(unix)]
use std::{
    ffi::CString,
    os::unix::io::{FromRawFd, OwnedFd},
};

#[cfg(unix)]
use nix::{
    libc,
    sys::wait::{waitpid, WaitStatus},
    unistd::{dup2, execvp, fork, pipe, ForkResult},
};

#[cfg(unix)]
const COMMAND_NOT_FOUND: i32 = 127;

const COMMAND_NOT_FOUND_MESSAGE: &str = "romash: command not found";
const COMMAND_OTHER_ERROR_MESSAGE: &str = "romash: something failed during command execution";

pub struct Executor;

impl Executor {
    /// Handles command execution
    pub fn run() {
        let process_path =
            util::get_process_current_directory().expect("error: failed to retrieve terminal path");
        let mut directory_manager = DirectoryManager::new(process_path);
        let mut env_manager =
            EnvManager::new().expect("error: failed to initialize environment variables handler");

        let stdin = io::stdin();
        let mut stdin_handle = stdin.lock();
        let mut input = String::new();

        // Unwrap is used here because when env_manager was created succesfully, USER env variable should exists
        let shell_prompt = format!(
            "[{}-romash]$ ",
            env_manager.get_value(USER_VARIABLE_KEY).unwrap()
        );

        loop {
            input.clear();

            print!("{}", shell_prompt.as_str());
            let _ = io::stdout().flush();

            match stdin_handle.read_line(&mut input) {
                Ok(0) => break,
                Ok(_) => {
                    let cmd = input.trim();
                    let cmd = env_manager.interpolate_env_variables(cmd);

                    if !cmd.is_empty() {
                        if cmd == "exit" || cmd.contains('\0') {
                            break;
                        }

                        let cmd = Command::from(cmd.as_str());

                        Self::run_command(
                            cmd,
                            input.as_str(),
                            &mut directory_manager,
                            &mut env_manager,
                        );
                    }
                }
                Err(e) => eprintln!("Error: {}", e),
            }
        }
    }

    /// Updates shell's env file or current context with new variable, depending on the operation type, returns error if any variable was given
    fn handle_env_update(
        env_manager: &mut EnvManager,
        input: &str,
        operation_type: EnvUpdate,
    ) -> Result<(), ()> {
        let result = util::parse_declarated_variable(input);

        match result {
            Some((key, value)) => {
                let _ = env_manager.update(key, value, operation_type);
                Ok(())
            }
            None => Err(()),
        }
    }

    /// Handles cd command
    fn handle_cd(directory_manager: &mut DirectoryManager, input: &str) {
        if directory_manager.change_directory(input).is_err() {
            println!("romash: cd: No such directory");
        }
    }

    /// Handles pwd command
    fn handle_pwd(directory_manager: &DirectoryManager) {
        println!("{}", directory_manager.path().display());
    }

    /// Runs a command
    fn run_command(
        cmd: Command,
        input: &str,
        directory_manager: &mut DirectoryManager,
        env_manager: &mut EnvManager,
    ) {
        let execution_block = cmd
            .execution_block_ref()
            .expect(COMMAND_OTHER_ERROR_MESSAGE);
        let program = execution_block.program();

        if program == "cd" {
            let params = execution_block.params();

            if cfg!(unix) && params.len() > 1 {
                Self::handle_cd(directory_manager, &params[1]);
            } else if cfg!(windows) && !params.is_empty() {
                Self::handle_cd(directory_manager, &params[0]);
            }
        } else if program == "pwd" {
            Self::handle_pwd(directory_manager);
        } else if program == "persist" {
            if Self::handle_env_update(env_manager, input, EnvUpdate::Persistent).is_err() {
                println!("romash: persist: Invalid variable declaration")
            }
        } else if program == "export" {
            if Self::handle_env_update(env_manager, input, EnvUpdate::Local).is_err() {
                println!("romash: export: Invalid variable declaration")
            }
        } else {
            Self::handle_execute_block(cmd);
        }
    }

    /// Handles not embedded command or a complex one
    #[cfg(unix)]
    fn handle_execute_block(cmd: Command) {
        let read_fd = unsafe { libc::dup(libc::STDIN_FILENO) };
        let read_fd = unsafe { OwnedFd::from_raw_fd(read_fd) };

        Self::execute_block(cmd, read_fd);
    }

    #[cfg(windows)]
    fn handle_execute_block(cmd: Command) {
        let stdin = Stdio::inherit();

        Self::execute_block(cmd, stdin);
    }

    /// Performs fork and command execution(panics if one of command elements contains null terminator)
    #[cfg(unix)]
    fn execute_block(mut cmd: Command, read_fd: OwnedFd) {
        match cmd.execution_block() {
            Some(execution_block) => {
                let program = execution_block.program();
                let program = util::character_sequence_to_cstring(program);

                let params = execution_block
                    .params()
                    .into_iter()
                    .map(|param| util::character_sequence_to_cstring(param))
                    .collect::<Vec<CString>>();

                // Creates this pipe to chain children processes
                let (new_read_fd, new_write_fd) = pipe().expect("romash: piping error");
                let is_there_further_child = cmd.execution_block_ref().is_some();

                match unsafe { fork() } {
                    Ok(ForkResult::Parent { child, .. }) => {
                        drop(new_write_fd);
                        drop(read_fd);

                        Self::execute_block(cmd, new_read_fd);

                        if let Ok(WaitStatus::Exited(_, exit_code)) = waitpid(child, None) && exit_code == COMMAND_NOT_FOUND {
                            eprintln!("{}", COMMAND_NOT_FOUND_MESSAGE);
                        }
                    },
                    Ok(ForkResult::Child) => {
                        let mut stdin_fd = unsafe { OwnedFd::from_raw_fd(libc::STDIN_FILENO) };
                        dup2(&read_fd, &mut stdin_fd).expect("Failed to dup2 stdin");

                        let mut stdout_fd = unsafe { OwnedFd::from_raw_fd(libc::STDOUT_FILENO) };

                        if is_there_further_child {
                            dup2(&new_write_fd, &mut stdout_fd).expect("Failed to dup2 stdout");
                        } else if let Some(consumers) = cmd.consumers() {
                            consumers.iter().for_each(|consumer| {
                                let _ = util::attach_file_to_fd(consumer.as_str(), &mut stdout_fd);
                            });
                        }

                        drop(read_fd);
                        drop(new_read_fd);
                        drop(new_write_fd);

                        let _ = execvp(&program, &params);

                        std::process::exit(COMMAND_NOT_FOUND);
                    },
                    Err(e) => eprintln!("\nError: {}", e)
                }
            }
            None => {
                drop(read_fd);
            }
        }
    }

    #[cfg(windows)]
    fn execute_block(mut cmd: Command, child_stdout: Stdio) {
        match cmd.execution_block() {
            Some(execution_block) => {
                let program = execution_block.program();
                let program = OsString::from(program.to_string());

                let params = execution_block
                    .params()
                    .into_iter()
                    .map(|param| OsString::from(param.to_string()))
                    .collect::<Vec<OsString>>();

                let is_there_further_child = cmd.execution_block_ref().is_some();

                let mut child = process::Command::new(program);

                if is_there_further_child {
                    let child = child
                        .args(params)
                        .stdin(child_stdout)
                        .stdout(Stdio::piped())
                        .spawn();

                    match child {
                        Ok(mut child) => {
                            let stdout_from_child =
                                child.stdout.take().expect("Couldn't take stdout");

                            Self::execute_block(cmd, Stdio::from(stdout_from_child));

                            child.wait().ok();
                        }
                        Err(err) => {
                            if let ErrorKind::NotFound = err.kind() {
                                eprintln!("{}", COMMAND_NOT_FOUND_MESSAGE);
                            } else {
                                eprintln!("{}", COMMAND_OTHER_ERROR_MESSAGE);
                            }
                        }
                    }
                } else {
                    let stdout = match cmd.consumers() {
                        Some(consumers) => {
                            // We already know that Command has at least consumers so this is secure
                            println!("{}", consumers[consumers.len() - 1].as_str());
                            util::get_file_handle(consumers[consumers.len() - 1].as_str())
                                .expect("Failed to retrieve file handle")
                        },
                        None => Stdio::inherit()
                    };

                    let child = child
                        .args(params)
                        .stdin(child_stdout)
                        .stdout(stdout)
                        .spawn();

                    match child {
                        Ok(mut child) => {
                            child.wait().ok();
                        }
                        Err(err) => {
                            if let ErrorKind::NotFound = err.kind() {
                                eprintln!("{}", COMMAND_NOT_FOUND_MESSAGE);
                            } else {
                                eprintln!("{}", COMMAND_OTHER_ERROR_MESSAGE);
                            }
                        }
                    }
                }
            }
            None => {}
        }
    }
}
