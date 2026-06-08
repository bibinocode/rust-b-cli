mod csv_ps;
mod gne_ps;

use anyhow::Result;

use crate::cli::{CliOpts, Command};

pub fn dispatch(cli: CliOpts) -> Result<()> {
    match cli.cmd {
        Command::Csv(opts) => csv_ps::process_csv(opts),
        Command::Gen(opts) => gne_ps::process_gen(opts),
    }
}
