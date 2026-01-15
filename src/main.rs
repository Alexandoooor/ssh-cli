use anyhow::{Context, Result};
use clap::Parser;
use logging::Logger;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

mod command;
mod command_runner;
mod config;
mod logging;
mod node;

use crate::command::Command;
use crate::config::Config;

/// Search for a pattern in a file and display the lines that contain it.
#[derive(Parser)]
struct Cli {
    /// The path to the file to read
    #[command(subcommand)]
    cmd: Option<Command>,
}

fn main() -> Result<()> {
    let config: Config = config::load_config()?;
    let args = Cli::parse();

    let command = match args.cmd {
        Some(Command::Config) => config.dump_config(),
        Some(Command::File { path }) => log_from_file(path, &config),
        Some(cmd) => ssh_command(&config, cmd),
        _ => Err(anyhow::anyhow!("Command not found")),
    };

    command
}

fn ssh_command(config: &Config, command: Command) -> Result<()> {
    command_runner::run(config, command)
}

fn log_from_file(path: PathBuf, config: &Config) -> Result<()> {
    let logger: Logger = Logger::new(&config.log_file_path, &Command::File { path: path.clone() });
    let file = File::open(&path).with_context(|| format!("Error reading `{}`", path.display()))?;
    let reader = BufReader::new(file);
    logger.output_lines(reader.lines().map(|l| l.expect("Bad line!")), false);
    Ok(())
}
