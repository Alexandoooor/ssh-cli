use anyhow::{Ok, Result};
use clap::Subcommand;

use std::fmt;

#[derive(Subcommand, Debug, Clone)]
pub enum Command {
    /// Print the config
    Config,
    /// Print the disk usage from a file
    File { path: std::path::PathBuf },
    /// Get the disk usage of the node
    Disk,
    /// Get date time
    Date,
}

impl Command {
    pub fn get_command(command: &Command) -> Result<String> {
        match command {
            Command::Disk => Ok(String::from("df -h")),
            Command::Date => Ok(String::from("date")),
            _ => Err(anyhow::anyhow!("Command not available: {:?}", command)),
        }
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let command_str = match *self {
            Command::Config => "config",
            Command::File { .. } => "file",
            Command::Disk => "build_disk",
            Command::Date => "date",
        };
        write!(f, "{}", command_str)
    }
}
