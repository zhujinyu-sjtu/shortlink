use md5::{Md5, Digest};

/// 短码验证算法
/// 基于PHP代码实现的MD5校验机制
pub fn validate_short_code(short_code: &str, md5_key: &str) -> bool {
    // 检查短码是否为空
    if short_code.is_empty() {
        return false;
    }
    
    // 使用传入的MD5密钥
    const BIT: usize = 7;
    
    // 取第一位作为校验位
    let pre_real = short_code.chars().nth(0);
    
    // 取除第一位外的其余部分
    let other = &short_code[1..];
    
    if let Some(pre_real_char) = pre_real {
        // 计算MD5值：other + md5_key
        let mut hasher = Md5::new();
        hasher.update(other);
        hasher.update(md5_key);
        let result = hasher.finalize();
        
        // 转换为十六进制字符串
        let md5_hex = format!("{:x}", result);
        
        // 取MD5结果的第BIT位(索引为BIT)
        if let Some(pre) = md5_hex.chars().nth(BIT) {
            // 比较校验位
            return pre_real_char == pre;
        }
    }
    
    false
}

/// 计算校验字符
fn calculate_check_char(md5_8_chars: &str) -> char {
    // 定义字符集 (排除容易混淆的字符)
    const CHAR_SET: &str = "abcdefghjkmnpqrstuvwxyz23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
    
    // 计算校验值
    let check_value = md5_8_chars.chars()
        .enumerate()
        .fold(0u64, |acc, (i, c)| {
            let value = u64::from_str_radix(&c.to_string(), 16).unwrap_or(0);
            acc + (i + 1) as u64 * value
        });
    
    // 对字符集长度取模
    let index = check_value % CHAR_SET.len() as u64;
    CHAR_SET.chars().nth(index as usize).unwrap_or('0')
}

/// 生成有效的短码
pub fn generate_short_code(real_code: &str) -> String {
    // 确保real_code是4位
    let real_code = if real_code.len() > 4 {
        real_code[0..4].to_string()
    } else if real_code.len() < 4 {
        format!("{:0<4}", real_code) // 不足4位补0
    } else {
        real_code.to_string()
    };
    
    // 计算MD5值
    let mut hasher = Md5::new();
    hasher.update(&real_code); // 借用而不是移动
    let result = hasher.finalize();
    let md5_hex = format!("{:x}", result);
    
    // 计算校验位
    let check_char = calculate_check_char(&md5_hex[0..8]);
    
    // 组合成5位短码
    format!("{}{}", real_code, check_char)
}