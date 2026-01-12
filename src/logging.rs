use crate::command::Command;

use ansi_term::ANSIString;
use ansi_term::Colour::{Green, Red, White, Yellow};
use anstyle as style;
use anyhow::Result;
use chrono::{DateTime, Utc};
use env_logger::Env;
use log::trace;
use std::fs::File;
use std::io::Write;

pub struct Logger {
    file: File,
    command: Command,
}

impl Logger {
    pub fn new(log_file_path: &str, command: &Command) -> Self {
        let current_utc: DateTime<Utc> = Utc::now();
        let timestamp_format = current_utc.format("%Y-%m-%d %H:%M:%S");
        let filename = format!("{}/{}_{timestamp_format}.log", log_file_path, command);
        let file = File::create(filename).expect("creation failed");
        Logger::configure();
        Logger {
            file,
            command: command.clone(),
        }
    }

    fn configure() {
        let mut builder = env_logger::Builder::from_env(Env::default().default_filter_or("trace"));
        builder
            .format(|buf, record| {
                let timestamp = buf.timestamp_seconds();
                let level_style = match record.level() {
                    log::Level::Debug => style::AnsiColor::Blue.on_default(),
                    log::Level::Info => style::AnsiColor::Yellow.on_default(),
                    log::Level::Warn => style::AnsiColor::Red
                        .on_default()
                        .effects(style::Effects::BOLD),
                    log::Level::Error => style::AnsiColor::Red
                        .on_default()
                        .effects(style::Effects::BOLD),
                    _ => style::AnsiColor::BrightWhite.on_default(),
                };
                writeln!(
                    buf,
                    "[{timestamp} {level_style}{:5}{level_style:#}] - {}",
                    record.level(),
                    record.args()
                )
            })
            .format_level(true)
            .format_timestamp_secs()
            .init();
    }

    fn write(&self, line: &str) {
        writeln!(&self.file, "{}", line).expect("write failed");
    }

    fn log_to_stdout(&self, line: String) -> Result<()> {
        match &self.command {
            Command::Disk => parse_disk(line),
            _ => Ok(trace!("{}", line)),
        }
    }

    pub fn output_lines<I>(&self, lines: I, log_to_file: bool)
    where
        I: Iterator<Item = String>,
    {
        lines.for_each(|line| {
            if log_to_file {
                self.write(&line);
            }
            let _ = self.log_to_stdout(line);
        });
    }
}

fn parse_disk(content: String) -> Result<()> {
    content.lines().for_each(|line| match line {
        x if x.contains("Filesystem") => trace!("{}", White.bold().underline().paint(x)),
        _ => {
            let splitted = line
                .split(" ")
                .map(|field| match field {
                    f if f.ends_with('%') => {
                        match f.strip_suffix("%").and_then(|f| f.parse::<i32>().ok()) {
                            Some(v) if v < 30 => Green.paint(field).to_string(),
                            Some(v) if v > 30 && v < 70 => Yellow.paint(field).to_string(),
                            Some(v) if v >= 70 && v < 85 => Red.paint(field).to_string(),
                            Some(v) if v >= 85 => Red.bold().paint(field).to_string(),
                            _ => field.to_string(),
                        }
                    }
                    _ => field.to_string(),
                })
                .collect::<Vec<_>>()
                .join(" ");

            trace!("{}", ANSIString::from(splitted));
        }
    });

    Ok(())
}
