# 短链接服务

高效、稳定的短链接系统，支持URL参数透传、缓存机制和访问日志记录。
linux下二进制文件（bin/shortlink-service）启动，配合数据库（init.sql）初始化，即可提供短链接服务。

## 功能特性

- 短链接生成与跳转
- URL参数透传功能
- 内存缓存机制，提高访问速度
- 详细的访问日志记录
- 支持多平台编译（Windows和Linux）
- 可配置的MD5密钥验证

## 目录结构

```
shortlink/
├── 开发文档/        # 开发相关文档
├── src/            # 源代码目录
│   ├── cache/      # 缓存模块
│   ├── db/         # 数据库模块
│   ├── logger/     # 日志模块
│   ├── models/     # 数据模型
│   ├── routes/     # 路由处理
│   ├── utils/      # 工具函数
│   └── main.rs     # 主程序入口
├── bin/            # 可执行文件目录
│   ├── shortlink-service      # 短链接服务可执行文件(linux)
├── init.sql        # 数据库初始化脚本
├── Cargo.toml      # Rust项目配置文件
└── README.md       # 项目说明文档

```

## 环境要求

- Rust 1.56+ 或更高版本
- MySQL 5.7+ 或更高版本
- Windows或Linux操作系统

## 安装与编译

### Windows编译方法

```bash
# 克隆仓库
git clone <repository_url>
cd shortlink

# 编译开发版本
cargo build

# 编译发布版本
cargo build --release

# 编译特定目标
target=x86_64-pc-windows-msvc
cargo build --release --target $target
```

### Linux编译方法

#### 直接在Linux环境编译

```bash
# 克隆仓库
git clone <repository_url>
cd shortlink

# 安装依赖（Ubuntu/Debian）
sudo apt update
sudo apt install build-essential
sudo apt install pkg-config libssl-dev

# 编译静态链接版本
cargo build --release --target x86_64-unknown-linux-musl
```

#### 使用WSL在Windows上编译Linux版本

```powershell
# 确保已安装WSL
# 在PowerShell中运行：
wsl bash -c 'source $HOME/.cargo/env && cd /mnt/d/traetest/shortlink && cargo build --target x86_64-unknown-linux-musl --release'
```

## 数据库配置

### 数据库结构

- **数据库名**: shortlink
- **表名**: shortlink

### 建表结构

```sql
CREATE TABLE IF NOT EXISTS shortlink (
    pk CHAR(5) NOT NULL COMMENT '短链接主键(短码)',
    url VARCHAR(256) NOT NULL COMMENT '长链接地址',
    add_time DATETIME NOT NULL COMMENT '添加时间',
    add_user VARCHAR(16) NOT NULL COMMENT '添加人',
    title VARCHAR(64) NOT NULL COMMENT '说明标题',
    flag TINYINT(1) NOT NULL DEFAULT 1 COMMENT '状态标记(0无效1有效)',
    PRIMARY KEY (pk)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='短链接表';

# 创建索引提高查询性能
CREATE INDEX idx_flag ON shortlink(flag);
```

### 初始化数据库

使用提供的SQL脚本初始化数据库：

```bash
mysql -u root -p < init.sql
```

## 运行与配置

### 启动参数说明

| 参数名 | 类型 | 默认值 | 说明 |
|-------|------|-------|------|
| --database-url | String | mysql://db_user:db_password@db_host:3306/db_shortlink | 数据库连接字符串 |
| --listen-addr | String | 0.0.0.0:3000 | 服务监听地址 |
| --log-file | String | ./access.log | 日志文件路径 |
| --md5-key | String | yourmd5key | MD5密钥（用于短码验证） |

### 启动示例

```bash
# 使用默认配置启动
./target/release/shortlink-service

# 自定义数据库连接启动
./target/release/shortlink-service --database-url="mysql://admin:password@localhost:3306/shortlink"

# 自定义监听端口启动
./target/release/shortlink-service --listen-addr="0.0.0.0:8080"

# 自定义MD5密钥启动
./target/release/shortlink-service --md5-key="your_secure_md5_key_here"

# 同时自定义多个参数
./target/release/shortlink-service \
  --database-url="mysql://admin:password@localhost:3306/shortlink" \
  --listen-addr="0.0.0.0:8080" \
  --log-file="/var/log/shortlink/access.log" \
  --md5-key="your_secure_md5_key_here"
```

## 短链接使用方法

### 基本使用

访问短链接的格式：`http://your-domain.com/{short_key}`

例如：`http://example.com/abcd1`

### URL参数透传

系统支持将访问时的GET参数透传到跳转链接。

#### 无参数跳转示例

当访问没有参数的短链接时，系统会自动添加默认参数 `?a9=1`：

- 访问：`http://example.com/abcd1`
- 实际跳转到：`https://www.example.com?a9=1`

#### 有参数跳转示例

当访问包含参数的短链接时，系统会智能地将参数透传到目标URL：

1. 如果目标URL没有参数：
   - 访问：`http://example.com/abcd1?utm_source=social&utm_campaign=summer`
   - 实际跳转到：`https://www.example.com?utm_source=social&utm_campaign=summer`

2. 如果目标URL已有参数：
   - 访问：`http://example.com/efgh2?utm_source=email`（假设efgh2指向 `https://www.github.com?tab=repositories`）
   - 实际跳转到：`https://www.github.com?tab=repositories&utm_source=email`

## 刷新缓存API

### API说明

系统提供了刷新缓存的API接口，可以在不重启服务的情况下重新加载数据库中的短链接数据。

### 安全验证

为了确保API的安全性，该API现在需要以下安全验证参数：

1. **时间戳验证**：请求时间必须在服务器时间的正负5分钟范围内
2. **MD5令牌验证**：使用启动时配置的md5key生成验证令牌

### 验证参数

- **timestamp**：Unix时间戳（秒）
- **token**：MD5加密的验证令牌，生成方式：`md5(timestamp + md5_key)`

### 接口详情

- **URL**: `/api/update-cache?timestamp=1686163200&token=e10adc3949ba59abbe56e057f20f883e`
- **方法**: POST
- **权限**: 需要时间戳和MD5令牌验证
- **响应格式**: 纯文本

### 使用示例

#### 生成令牌的PHP示例代码
```php
$md5_key = "your_md5_key_from_config";
$timestamp = time();
$token = md5($timestamp . $md5_key);

// 构建请求URL
$url = "http://example.com/api/update-cache?timestamp=$timestamp&token=$token";

// 使用curl发送请求
$ch = curl_init();
curl_setopt($ch, CURLOPT_URL, $url);
curl_setopt($ch, CURLOPT_POST, 1);
curl_setopt($ch, CURLOPT_RETURNTRANSFER, true);
$response = curl_exec($ch);
curl_close($ch);

echo $response;
```

#### 命令行curl示例
```bash
# 生成时间戳
TIMESTAMP=$(date +%s)

# 假设md5_key为"your_md5_key"
MD5_KEY="your_md5_key"

# 生成token（需要安装md5sum工具）
TOKEN=$(echo -n "${TIMESTAMP}${MD5_KEY}" | md5sum | cut -d' ' -f1)

# 发送请求
curl -X POST "http://example.com/api/update-cache?timestamp=${TIMESTAMP}&token=${TOKEN}"

# 成功响应示例
Cache updated successfully. Current cache size: 10

# 失败响应示例
Failed to update cache: Database connection error
```

### 错误响应

- 缺少时间戳或token参数：HTTP 400 - "Missing timestamp parameter" 或 "Missing token parameter"
- 时间戳格式错误：HTTP 400 - "Invalid timestamp format"
- 时间戳过期：HTTP 400 - "Timestamp expired or invalid"
- Token验证失败：HTTP 403 - "Invalid or expired token"
- 服务器错误：HTTP 500 - "Failed to update cache: 错误详情"

## 短码生成与验证算法

### 短码验证机制

短链接系统使用MD5校验机制来确保短码的有效性和安全性。

#### 算法原理

1. 短码格式为5位字符
2. 第一位为校验字符
3. 后四位为实际短码
4. 校验字符通过后四位短码与MD5密钥生成

#### PHP实现的验证代码

```php
function validate_short_code($short_code, $md5_key) {
    // 检查短码是否为空
    if (empty($short_code)) {
        return false;
    }
    
    $BIT = 7;
    
    // 取第一位作为校验位
    $pre_real = substr($short_code, 0, 1);
    
    // 取除第一位外的其余部分
    $other = substr($short_code, 1);
    
    if ($pre_real) {
        // 计算MD5值：other + md5_key
        $md5_hex = md5($other . $md5_key);
        
        // 取MD5结果的第BIT位(索引为BIT)
        $pre = substr($md5_hex, $BIT, 1);
        
        // 比较校验位
        return $pre_real === $pre;
    }
    
    return false;
}
```

### MD5密钥配置

MD5密钥通过命令行参数 `--md5-key` 配置：

```bash
./target/release/shortlink-service --md5-key="your_secure_md5_key_here"
```

**注意**：在生产环境中，请使用强随机密钥，并妥善保管。不要使用默认的 "yourmd5key"。

## 日志记录

系统会记录以下访问信息到日志文件（默认为 `./access.log`）：

- 时间戳
- 短链接码
- 访问者IP地址
- User-Agent信息
- 访问状态（success, not_found, invalid_key, error）

## 性能优化

1. 使用内存缓存减少数据库查询
2. 数据库表添加索引优化查询性能
3. 支持静态编译，便于部署到不同环境
4. 使用异步非阻塞I/O，提高并发处理能力

## 错误处理

系统提供以下错误页面：

- `/error/invalid`: 无效的短链接格式
- `/error/not_found`: 短链接不存在
- `/error/system`: 系统内部错误

## 许可证

[MIT License](LICENSE)

## 贡献指南

欢迎提交Issue和Pull Request。

## 联系方式

如有问题，请通过Issues反馈。