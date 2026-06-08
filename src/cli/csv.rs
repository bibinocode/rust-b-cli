use clap::Args;

use crate::utils::fs::verify_file;

#[derive(Debug, Args)]
pub struct CsvCommand {
    #[arg(short, long, value_parser = verify_file, default_value = "-", help = "输入文件")]
    pub input: String,
    #[arg(short, long, help = "输出文件", default_value = "output.json")]
    pub output: String,
    #[arg(short, long, default_value_t = ',', help = "分隔符")]
    pub delimiter: char,
    #[arg(long, default_value_t = true, help = "是否包含表头")]
    pub header: bool,
}
