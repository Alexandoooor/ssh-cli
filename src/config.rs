use core::fmt;

use anyhow::{Ok, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub log_file_path: String,
}

impl ::std::default::Default for Config {
    fn default() -> Self {
        Self {
            log_file_path: String::from("/tmp"),
        }
    }
}

impl fmt::Display for Config {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "log_file_path: {}", self.log_file_path)
    }
}

impl Config {
    pub fn dump_config(&self) -> Result<()> {
        let config_path = confy::get_configuration_file_path("ssh-cli", "config");
        match config_path {
            std::result::Result::Ok(v) => println!("Config path: {:#?}", v),
            Err(_) => println!("Could not find config"),
        }
        println!("{}", &self);
        Ok(())
    }
}

pub fn load_config() -> core::result::Result<Config, confy::ConfyError> {
    confy::load("ssh-cli", "config")
}
