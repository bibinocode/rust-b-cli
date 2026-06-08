use clap::Args;
use anyhow::{Ok, Result};
use std::str::FromStr;
use crate::utils::fs::verify_file;



// 自定义格式化枚举类型
#[derive(Debug,Clone,Copy)]
pub enum OutputFormat {
    Json,
    Yaml
}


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
    #[arg(short,long, value_parser = parse_format, default_value = "json")]
    pub format:OutputFormat
}



fn parse_format(format:&str) -> Result<OutputFormat,anyhow::Error> {
    format.parse()
}


// OutputFormat 为了满足 Parser 参数解析
// 需要实现 From 给 程序内部 做类型转换
impl From<OutputFormat> for &'static str {
    fn from(value: OutputFormat) -> Self {
        match value {
            OutputFormat::Json => "json",
            OutputFormat::Yaml => "yaml"
        }
    }
}

// 用来做 字符串 -> 自定义枚举类型的转换 输入 bcli csv --format json 的时候就会拿到 json 字符串
// 然后就可以自动调用 OutputFormat::from_str("json") 变成 OutputFormat::Json 类型
// 给用户输入解析强类型
impl FromStr for  OutputFormat {
    type Err = anyhow::Error;
    fn from_str(s:&str) -> Result<Self,Self::Err> {
        match s {
            "json" => Ok(OutputFormat::Json),
            "yaml" => Ok(OutputFormat::Yaml),
            _ => Err(anyhow::anyhow!("错误输入"))
        }
    }
}