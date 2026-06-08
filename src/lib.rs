pub mod cli;
pub mod process;
pub mod utils;

use anyhow::Result;
use clap::Parser;

pub fn run() -> Result<()> {
    let cli = cli::CliOpts::parse();
    process::dispatch(cli)
}
