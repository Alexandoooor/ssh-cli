use crate::command::Command;
use crate::config::Config;
use crate::logging::Logger;

use anyhow::{Ok, Result};
use indicatif::{ProgressBar, ProgressStyle};
use ssh2::Session;
use std::io::prelude::*;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone)]
pub struct CommandResult {
    pub header: String,
    pub output: String,
}

pub fn run(config: &Config, command: Command) -> Result<()> {
    let logger: Logger = Logger::new(&config.log_file_path, &command);

    let progress_bar = Arc::new(ProgressBar::new(config.nodes.len().try_into().unwrap()));
    progress_bar.set_style(
        ProgressStyle::default_bar()
            .template(
                "{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos}/{len} ({eta})",
            )
            .unwrap()
            .progress_chars("#>-"),
    );
    let progress_counter = Arc::new(Mutex::new(0));

    let mut threads = vec![];
    for node in &config.nodes {
        let progress_bar = Arc::clone(&progress_bar);
        let progress_counter = Arc::clone(&progress_counter);

        let host = node.host.to_string() + ":22";
        let node = node.clone();

        let command_str =
            Command::get_command(&command).expect(&format!("Invalid command: {:?}", command));

        threads.push(thread::spawn(move || -> CommandResult {
            let tcp = TcpStream::connect(&host).unwrap();
            let mut sess = Session::new().unwrap();
            sess.set_tcp_stream(tcp);
            sess.handshake().unwrap();
            sess.userauth_agent(&node.user).unwrap();

            let mut channel = sess.channel_session().unwrap();
            channel.exec(&command_str).unwrap();

            let mut output = String::new();
            channel.read_to_string(&mut output).unwrap();

            let mut num = progress_counter.lock().unwrap();
            *num += 1;
            progress_bar.inc(1);

            CommandResult {
                header: format!(
                    "<HEADER>User: {}, Host: {}, Command: {}",
                    node.user, host, command_str
                ),
                output: output,
            }
        }));
    }

    let result: Vec<CommandResult> = threads
        .into_iter()
        .filter_map(|handle| handle.join().ok())
        .collect();

    progress_bar.finish();

    let flat_result: Vec<String> = result
        .into_iter()
        .flat_map(|command_result| {
            std::iter::once(command_result.header).chain(
                command_result
                    .output
                    .lines()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>(),
            )
        })
        .collect();

    logger.output_lines(flat_result.into_iter(), true);
    Ok(())
}
