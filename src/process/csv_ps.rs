use anyhow::Result;
use csv::Reader;
use serde_json;
use serde_yaml;
use std::fs;
use crate::cli::{CsvCommand, OutputFormat};

// 处理 csv 子命令：
pub fn process_csv(cmd: CsvCommand) -> Result<()> {
    // 根据输入路径创建 csv 读取器
    // 这里用 &cmd.input 是借用，不拿走所有权
    let mut reader = Reader::from_path(&cmd.input)?;

    // 读取表头，例如：
    // name,age,city
    // clone 的原因是 headers() 返回的是借用，
    // 而后面我们还要继续使用 reader 读取 records()，所以拷贝一份更方便（因为借用和读取不能同时进行，原子性）
    let headers = reader.headers()?.clone();

    // 预先分配一个容量为 128 的 Vec，用来存放最终的每一行结果
    // 这里只是性能优化，不是必须
    let mut ret = Vec::with_capacity(128);

    // 遍历 csv 的每一行数据（不包含表头）
    for result in reader.records() {
        // result 的类型是 csv::Result<StringRecord>
        // 用 ? 可以在出错时直接向上返回错误
        let record = result?;

        // 把“表头”和“当前行的值”一一配对，组装成一个 JSON 对象
        //
        // 例如：
        // headers = ["name", "age"]
        // record  = ["Tom", "20"]
        //
        // zip 之后会得到：
        // [("name", "Tom"), ("age", "20")]
        //
        // 再通过 map 转成：
        // {
        //   "name": "Tom",
        //   "age": "20"
        // }
        let obj: serde_json::Map<String, serde_json::Value> = headers
            .iter()
            .zip(record.iter())
            // k 是列名，v 是当前单元格的值
            // to_string() 是因为最终我们要拥有自己的 String 数据
            // serde_json::Value::String(...) 表示把值包装成 JSON 字符串
            .map(|(k, v)| (k.to_string(), serde_json::Value::String(v.to_string())))
            // collect() 会把迭代器收集成 serde_json::Map
            .collect();

        // 把这一行包装成 JSON Object，再放进结果数组 ret
        ret.push(serde_json::Value::Object(obj));
    }

    // 根据命令行参数指定的输出格式，序列化最终结果
    let content = match cmd.format {
        // 输出为格式化后的 JSON，便于阅读
        OutputFormat::Json => serde_json::to_string_pretty(&ret)?,
        // 输出为 YAML
        OutputFormat::Yaml => serde_yaml::to_string(&ret)?,
    };

    // 把序列化后的文本写入输出文件
    fs::write(&cmd.output, content)?;

    // 函数执行成功
    Ok(())
}
