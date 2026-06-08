# BCli

> 使用 Rust 编写的 Cli工具，学习阶段项目

## 功能

- [X] 解析 csv 到 json、yaml、toml
- [ ] 随机密码生成
- [ ] base64 编码/解码
- [ ] 文本签名
- [ ] Http 文件服务

## 知识点

一、cargo 的 features 可以用来控制依赖库的安装选型，以此来控制编译程序的体积大小。

例如通过：

```shell
cargo add serde --features derive
```

可以只安装 serde 的 derive（派生宏） 功能，而不是全部功能。

用到的相关包：

- clap (命令行参数解析)
- serde (序列化/反序列化)
- serde-json (JSON 序列化/反序列化)
- csv (CSV 文件解析)
- anyhow (错误处理 -> ? 操作符自动转换错误类型 而无需手动实现 Display trait)
- zxcvbn (密码强度检测)

可以利用 `Deserialize` 来解析序列化，进行 csv 到 json 的转换

## 项目结构组织

```text

src/
├─ cli/             # 只放 clap 参数
├─ commands/        # 每个子命令的执行入口
├─ services/        # 具体业务逻辑
├─ models/          # 数据结构
├─ utils/           # 工具函数
└─ error.rs         # 统一错误

```
