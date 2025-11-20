use chrono::{DateTime, Utc, FixedOffset};
use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::RwLock;
use tokio::spawn;
use tokio::time::{self, Duration};

#[derive(Debug, Clone)]
pub struct AccessLog {
    pub timestamp: DateTime<Utc>,
    pub short_key: String,
    pub ip: String,
    pub user_agent: String,
    pub status: String, // "success", "invalid_key", "not_found"等
    pub target_url: Option<String>,
}

// AccessLog的方法实现
impl AccessLog {
    // 获取东八区时间的辅助方法
    pub fn timestamp_cst(&self) -> DateTime<FixedOffset> {
        // 东八区(UTC+8)
        let cst = FixedOffset::east_opt(8 * 3600).unwrap();
        self.timestamp.with_timezone(&cst)
    }
}

pub struct LogManager {
    buffer: Arc<RwLock<VecDeque<AccessLog>>>,
    log_file: PathBuf,
    max_buffer_size: usize,
    write_interval: Duration,
}

impl LogManager {
    pub fn new(log_file: PathBuf) -> Self {
        let manager = Self {
            buffer: Arc::new(RwLock::new(VecDeque::new())),
            log_file,
            max_buffer_size: 1000,
            write_interval: Duration::from_secs(10),
        };
        
        // 启动异步写入任务
        manager.start_async_writer();
        
        manager
    }
    
    /// 启动异步写入任务
    fn start_async_writer(&self) {
        let buffer = self.buffer.clone();
        let log_file = self.log_file.clone();
        let write_interval = self.write_interval.clone();
        
        spawn(async move {
            let mut timer = time::interval(write_interval);
            
            loop {
                timer.tick().await;
                if let Err(e) = Self::flush_buffer(&buffer, &log_file).await {
                    eprintln!("Failed to write logs: {}", e);
                }
            }
        });
    }
    
    /// 缓冲日志到内存
    pub fn log(&self, log: AccessLog) {
        let mut buffer = self.buffer.write();
        
        // 检查缓冲区大小，如果超过限制则立即写入
        if buffer.len() >= self.max_buffer_size {
            // 释放写锁，避免在写入文件时阻塞
            drop(buffer);
            
            // 异步写入文件
            let buffer_clone = self.buffer.clone();
            let log_file_clone = self.log_file.clone();
            spawn(async move {
                if let Err(e) = Self::flush_buffer(&buffer_clone, &log_file_clone).await {
                    eprintln!("Failed to write logs (buffer full): {}", e);
                }
            });
            
            // 重新获取锁并添加日志
            let mut buffer = self.buffer.write();
            buffer.push_back(log);
        } else {
            buffer.push_back(log);
        }
    }
    
    /// 异步刷新缓冲区到文件
    async fn flush_buffer(buffer: &Arc<RwLock<VecDeque<AccessLog>>>, log_file: &PathBuf) -> io::Result<()> {
        // 获取要写入的日志（批量取出）
        let logs_to_write: Vec<AccessLog> = {
            let mut buffer = buffer.write();
            buffer.drain(..).collect()
        };
        
        if logs_to_write.is_empty() {
            return Ok(());
        }
        
        // 构建日志内容
        let log_content: String = logs_to_write.iter()
            .map(|log| {
                format!("[{}] short_key={}, ip={}, status={}, user_agent={}, target_url={}",
                    log.timestamp_cst().format("%Y-%m-%d %H:%M:%S"),
                    log.short_key,
                    log.ip,
                    log.status,
                    log.user_agent.replace(",", "\\,") , // 处理逗号
                    log.target_url.clone().unwrap_or_else(|| "-".to_string())
                )
            })
            .collect::<Vec<_>>()
            .join("\n") + "\n";
        
        // 写入文件
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_file)?;
        
        file.write_all(log_content.as_bytes())?;
        file.flush()?;
        
        Ok(())
    }
    
    /// 同步刷新所有日志（用于程序关闭时）
    pub fn sync_flush(&self) -> io::Result<()> {
        let logs_to_write: Vec<AccessLog> = {
            let mut buffer = self.buffer.write();
            buffer.drain(..).collect()
        };
        
        if logs_to_write.is_empty() {
            return Ok(());
        }
        
        // 构建日志内容
        let log_content: String = logs_to_write.iter()
            .map(|log| {
                format!("[{}] short_key={}, ip={}, status={}, user_agent={}, target_url={}",
                    log.timestamp_cst().format("%Y-%m-%d %H:%M:%S"),
                    log.short_key,
                    log.ip,
                    log.status,
                    log.user_agent.replace(",", "\\,") ,
                    log.target_url.clone().unwrap_or_else(|| "-".to_string())
                )
            })
            .collect::<Vec<_>>()
            .join("\n") + "\n";
        
        // 写入文件
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_file)?;
        
        file.write_all(log_content.as_bytes())?;
        file.flush()?;
        
        Ok(())
    }
}

pub type SharedLogger = Arc<LogManager>;

pub fn create_shared_logger(log_file_path: &str) -> SharedLogger {
    Arc::new(LogManager::new(PathBuf::from(log_file_path)))
}