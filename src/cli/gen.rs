use clap::Args;

#[derive(Debug, Args)]
pub struct GenPassCommand {
    #[arg(short, long, default_value_t = 16, help = "密码长度")]
    pub length: u8,
    #[arg(long, default_value_t = true, help = "包含大写字母")]
    pub uppercase: bool,
    #[arg(long, default_value_t = true, help = "包含小写字母")]
    pub lowercase: bool,
    #[arg(long, default_value_t = true, help = "包含数字")]
    pub numbers: bool,
    #[arg(long, default_value_t = true, help = "包含特殊字符")]
    pub symbols: bool,
}
