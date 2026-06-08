use anyhow::{anyhow, Result};
use rand::seq::{IndexedRandom, SliceRandom};
use zxcvbn::{zxcvbn, Score};

use crate::cli::GenPassCommand;

const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
const LOWER: &[u8] = b"abcdefghijkmnopqrstuvwxyz";
const NUMBER: &[u8] = b"123456789";
const SYMBOL: &[u8] = b"!@#$%^&*_";

pub fn process_gen(cmd: GenPassCommand) -> Result<()> {
    // 统计当前启用了多少类字符
    // bool 转成 u8 后：true = 1，false = 0
    // 例如启用大写+数字，则 required = 2
    let required =
        cmd.uppercase as u8 + cmd.lowercase as u8 + cmd.numbers as u8 + cmd.symbols as u8;

    // 至少要开启一种字符类型，否则根本没法生成密码
    if required == 0 {
        return Err(anyhow!("至少要启用一种字符类型"));
    }

    // 如果要求密码长度小于“已启用字符类型数”，就无法做到“每类至少一个”
    // 比如开启了 4 类字符，但长度只给 3，这是不可能满足的
    if cmd.length < required {
        return Err(anyhow!("密码长度不能小于启用的字符类型数量"));
    }

    // 创建随机数生成器
    let mut rng = rand::rng();

    // password: 最终生成的密码（二进制字节形式）
    // chars: 当前允许使用的“总字符池”
    let mut password = Vec::new();
    let mut chars = Vec::new();

    // 如果启用了大写：
    // 1. 把所有大写字符加入总字符池
    // 2. 先随机挑一个放进 password，保证最终密码里一定包含大写
    if cmd.uppercase {
        chars.extend_from_slice(UPPER);
        password.push(*UPPER.choose(&mut rng).unwrap());
    }

    // 如果启用了小写，也先保底放一个
    if cmd.lowercase {
        chars.extend_from_slice(LOWER);
        password.push(*LOWER.choose(&mut rng).unwrap());
    }

    // 如果启用了数字，也先保底放一个
    if cmd.numbers {
        chars.extend_from_slice(NUMBER);
        password.push(*NUMBER.choose(&mut rng).unwrap());
    }

    // 如果启用了符号，也先保底放一个
    if cmd.symbols {
        chars.extend_from_slice(SYMBOL);
        password.push(*SYMBOL.choose(&mut rng).unwrap());
    }

    // 到这里，password 里已经有“每种启用类型至少一个字符”
    // 剩余长度再从总字符池里随机补齐
    for _ in 0..(cmd.length - required) {
        password.push(*chars.choose(&mut rng).unwrap());
    }

    // 前面保底字符的加入顺序是固定的：
    // 大写 -> 小写 -> 数字 -> 符号
    // 所以这里再整体打乱，避免密码前几位出现明显规律
    password.shuffle(&mut rng);

    // Vec<u8> 转成 String
    let password = String::from_utf8(password)?;

    // 用 zxcvbn 分析密码强度
    // 第二个参数是“和用户有关的敏感词列表”，比如用户名、邮箱、生日等
    // 这里先传空数组，表示不额外提供上下文
    let estimate = zxcvbn(&password, &[]);
    let score = estimate.score();

    // 输出密码本身和强度等级
    println!("{password}");
    println!("strength: {} ({})", score as u8, score_label(score));

    Ok(())
}

// 把 zxcvbn 的强度分数映射成更容易读懂的文本
fn score_label(score: Score) -> &'static str {
    match score {
        Score::Zero => "very weak",
        Score::One => "weak",
        Score::Two => "fair",
        Score::Three => "strong",
        Score::Four => "very strong",
        // Score 是 non-exhaustive，未来库作者可能新增枚举值
        // 所以这里必须保留兜底分支
        _ => "unknown",
    }
}
