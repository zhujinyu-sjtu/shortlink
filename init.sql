-- 短链接系统数据库初始化脚本

-- 创建数据库（如果不存在）
CREATE DATABASE IF NOT EXISTS shortlink DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

-- 使用数据库
USE shortlink;

-- 创建shortlink表
CREATE TABLE IF NOT EXISTS shortlink (
    pk CHAR(5) NOT NULL COMMENT '短链接主键(短码)',
    url VARCHAR(256) NOT NULL COMMENT '长链接地址',
    add_time DATETIME NOT NULL COMMENT '添加时间',
    add_user VARCHAR(16) NOT NULL COMMENT '添加人',
    title VARCHAR(64) NOT NULL COMMENT '说明标题',
    flag TINYINT(1) NOT NULL DEFAULT 1 COMMENT '状态标记(0无效1有效)',
    PRIMARY KEY (pk)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='短链接表';

-- 插入测试数据（包含有效的5位短码）
INSERT INTO shortlink (pk, url, add_time, add_user, title, flag) VALUES
('abcd1', 'https://www.example.com', NOW(), 'admin', '示例网站', 1),
('efgh2', 'https://www.github.com', NOW(), 'admin', 'GitHub', 1),
('ijkl3', 'https://www.rust-lang.org', NOW(), 'admin', 'Rust官网', 1),
('mnop4', 'https://docs.rs', NOW(), 'admin', 'Rust文档', 1),
('qrst5', 'https://tokio.rs', NOW(), 'admin', 'Tokio官网', 1)
ON DUPLICATE KEY UPDATE 
    url = VALUES(url),
    add_time = VALUES(add_time),
    add_user = VALUES(add_user),
    title = VALUES(title),
    flag = VALUES(flag);

-- 创建索引以提高查询性能
CREATE INDEX idx_flag ON shortlink(flag);

-- 查看创建的表结构
DESCRIBE shortlink;

-- 查看插入的数据
SELECT * FROM shortlink;