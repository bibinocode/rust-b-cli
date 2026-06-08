mod csv;
mod r#gen;

use clap::{Parser, Subcommand};

pub use self::csv::{CsvCommand, OutputFormat};
pub use self::r#gen::GenPassCommand;

#[derive(Parser, Debug)]
#[command(
    name = "bcli",
    version,
    about = "A simple CLI tool",
    long_about = None
)]
pub struct CliOpts {
    #[command(subcommand)]
    pub cmd: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(name = "csv", about = "解析 csv 文件")]
    Csv(CsvCommand),
    #[command(name = "gen", about = "生成密码")]
    Gen(GenPassCommand),
}
