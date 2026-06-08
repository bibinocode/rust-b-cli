use std::path::Path;

pub fn verify_file(file_name: &str) -> Result<String, String> {
    if file_name == "-" || Path::new(file_name).exists() {
        Ok(file_name.to_string())
    } else {
        Err(format!("文件不存在: {file_name}"))
    }
}
