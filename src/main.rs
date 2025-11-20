use axum::Server;
use clap::Parser;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::signal;
use tokio::time::sleep;

use shortlink_service::cache::create_shared_cache;
use shortlink_service::db::Database;
use shortlink_service::logger::create_shared_logger;
use shortlink_service::routes::{create_router, AppState};

// 命令行参数结构
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 数据库连接字符串
    #[arg(
        long,
        default_value = "mysql://db_user:db_password@db_host:3306/db_shortlink"
    )]
    database_url: String,

    /// 服务监听地址
    #[arg(long, default_value = "0.0.0.0:3000")]
    listen_addr: String,

    /// 日志文件路径
    #[arg(long, default_value = "./access.log")]
    log_file: String,

    /// MD5密钥（用于短码验证）
    #[arg(long, default_value = "yourmd5key")]
    md5_key: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 解析命令行参数
    let args = Args::parse();

    // 初始化日志
    env_logger::init();
    log::info!("短链接服务启动中...");

    // 尝试连接数据库（带重试机制）
    let database = loop {
        match Database::new(&args.database_url).await {
            Ok(db) => {
                log::info!("数据库连接成功");
                break Arc::new(db);
            }
            Err(e) => {
                log::error!("数据库连接失败: {}, 5秒后重试...", e);
                sleep(Duration::from_secs(5)).await;
            }
        }
    };

    // 初始化缓存
    let cache = create_shared_cache();

    // 预加载数据到缓存
    match database.load_all_short_links().await {
        Ok(links) => {
            cache.update_all(links.clone());
            log::info!("缓存初始化成功，加载了 {} 条短链接", links.len());
        }
        Err(e) => {
            log::error!("缓存初始化失败: {}", e);
        }
    }

    // 初始化日志管理器
    let logger = create_shared_logger(&args.log_file);
    log::info!("日志管理器初始化成功，日志文件: {}", args.log_file);

    // 创建应用状态
    let app_state = AppState {
        cache,
        database,
        logger,
        md5_key: args.md5_key.clone(),
    };

    // 创建路由
    let app = create_router(app_state.clone());

    // 解析监听地址
    let addr: SocketAddr = args.listen_addr.parse()?;
    log::info!("服务启动在地址: {}", addr);

    // 启动服务器，使用标准的make_service
    let server = Server::bind(&addr)
        .serve(app.into_make_service())
        .with_graceful_shutdown(shutdown_signal(app_state));

    // 等待服务器关闭
    if let Err(e) = server.await {
        log::error!("服务器错误: {}", e);
    }

    log::info!("服务已停止");
    Ok(())
}

// 优雅关闭处理
async fn shutdown_signal(app_state: AppState) {
    // 等待中断信号
    let ctrl_c = async {
        signal::ctrl_c().await.expect("无法监听Ctrl+C信号");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("无法监听终止信号")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => log::info!("收到Ctrl+C信号，开始优雅关闭..."),
        _ = terminate => log::info!("收到终止信号，开始优雅关闭..."),
    }

    // 关闭前刷新日志
    log::info!("刷新日志缓冲区...");
    if let Err(e) = app_state.logger.sync_flush() {
        log::error!("刷新日志失败: {}", e);
    }

    log::info!("正在关闭服务器...");
}
