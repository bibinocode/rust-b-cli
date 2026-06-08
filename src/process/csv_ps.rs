use anyhow::Result;

use crate::cli::CsvCommand;

pub fn process_csv(opts: CsvCommand) -> Result<()> {
    println!("开始处理 CSV:");
    println!("  input: {}", opts.input);
    println!("  output: {}", opts.output);
    println!("  delimiter: {}", opts.delimiter);
    println!("  header: {}", opts.header);
    Ok(())
}
