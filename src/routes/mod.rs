use axum::{extract::{Path, State}, http::{Request, StatusCode}, middleware::{self, Next}, response::{Html, IntoResponse, Redirect}, routing::{get, post}, Router};
use crate::cache::{SharedCache};
use crate::db::Database;
use crate::logger::SharedLogger;
use crate::utils::validate_short_code;
use chrono::Utc;
use md5::Digest;
use std::collections::HashMap;
use std::sync::Arc;



// 应用程序状态
#[derive(Clone)]
pub struct AppState {
    pub cache: SharedCache,
    pub database: Arc<Database>,
    pub logger: SharedLogger,
    pub md5_key: String,
}

// 构建目标URL，处理参数透传和默认参数
fn build_target_url(base_url: &str, query_params: &axum::extract::Query<HashMap<String, String>>) -> String {
    // 判断基础URL是否已经包含查询参数
    let has_params = base_url.contains('?');
    
    // 构建最终URL
    let mut result = String::from(base_url);
    
    // 有查询参数需要透传
    let is_empty_query = query_params.is_empty();
    
    // 如果没有参数，添加默认参数?a9=1
    if !has_params && is_empty_query {
        result.push_str("?a9=1");
    } else {
        // 如果有查询参数
        if !is_empty_query {
            // 构建查询字符串
            let mut query_string = String::new();
            
            // 如果基础URL已经有参数，使用&连接；否则使用?连接
            if has_params {
                result.push('&');
            } else {
                result.push('?');
            }
            
            // 添加所有查询参数
            for (i, (key, value)) in query_params.iter().enumerate() {
                if i > 0 {
                    query_string.push('&');
                }
                query_string.push_str(&format!("{}={}", key, value));
            }
            
            result.push_str(&query_string);
        } else if !has_params {
            // 没有查询参数但需要添加默认参数
            result.push_str("?a9=1");
        }
    }
    
    result
}



// 短链接跳转处理
async fn redirect_handler(Path(short_key): Path<String>, State(state): State<AppState>, query: axum::extract::Query<HashMap<String, String>>) -> impl IntoResponse {
    // 验证短码格式
    if !validate_short_code(&short_key, &state.md5_key) {
        return Redirect::to("/error/invalid").into_response();
    }
    
    // 先从缓存查询
    if let Some(link) = state.cache.get(&short_key) {
        let target_url = build_target_url(&link.url, &query);
        return Redirect::to(&target_url).into_response();
    }
    
    // 缓存未命中，从数据库查询
    match state.database.get_short_link(&short_key).await {
        Ok(Some(link)) => {
            // 更新缓存
            state.cache.set(link.clone());
            let target_url = build_target_url(&link.url, &query);
            Redirect::to(&target_url).into_response()
        },
        Ok(None) => Redirect::to("/error/not_found").into_response(),
        Err(_) => Redirect::to("/error/system").into_response(),
    }
}

// 缓存更新API处理
async fn update_cache_handler(State(state): State<AppState>, query: axum::extract::Query<HashMap<String, String>>) -> impl IntoResponse {
    // 验证请求参数
    let timestamp = match query.get("timestamp") {
        Some(ts) => match ts.parse::<i64>() {
            Ok(ts) => ts,
            Err(_) => {
                return (StatusCode::BAD_REQUEST, "Invalid timestamp format").into_response();
            }
        },
        None => {
            return (StatusCode::BAD_REQUEST, "Missing timestamp parameter").into_response();
        }
    };
    
    let token = match query.get("token") {
        Some(t) => t,
        None => {
            return (StatusCode::BAD_REQUEST, "Missing token parameter").into_response();
        }
    };
    
    // 时间验证：检查时间戳是否在系统时间正负5分钟内
    let current_time = Utc::now().timestamp();
    let time_diff = (current_time - timestamp).abs();
    const FIVE_MINUTES: i64 = 5 * 60; // 5分钟的秒数
    
    if time_diff > FIVE_MINUTES {
        return (StatusCode::BAD_REQUEST, "Timestamp expired or invalid").into_response();
    }
    
    // MD5令牌验证
    // 生成预期的token: md5(timestamp + md5_key)
    let data_to_hash = format!("{}{}", timestamp, state.md5_key);
    let mut hasher = md5::Md5::new();
    hasher.update(data_to_hash.as_bytes());
    let result = hasher.finalize();
    let expected_token = format!("{:x}", result);
    
    // 比较token是否匹配
    if token != &expected_token {
        return (StatusCode::FORBIDDEN, "Invalid or expired token").into_response();
    }
    
    // 验证通过，执行缓存更新
    match state.database.load_all_short_links().await {
        Ok(links) => {
            // 更新缓存
            state.cache.update_all(links);
            
            let response = format!("Cache updated successfully. Current cache size: {}", 
                state.cache.size());
            
            (StatusCode::OK, response).into_response()
        },
        Err(e) => {
            let error_response = format!("Failed to update cache: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, error_response).into_response()
        },
    }
}

// 错误页面处理
async fn error_handler(Path(error_type): Path<String>) -> impl IntoResponse {
    let (title, message) = match error_type.as_str() {
        "invalid" => ("无效的短链接", "您输入的短链接格式不正确或已被篡改。"),
        "not_found" => ("短链接不存在", "您查找的短链接不存在或已失效。"),
        "system" => ("系统错误", "系统内部错误，请稍后再试。"),
        _ => ("未知错误", "发生未知错误。"),
    };
    
    let html = format!("<html><head><title>{}</title><meta charset=\"UTF-8\"></head><body><div style=\"text-align:center;background:white;padding:40px;border-radius:8px;box-shadow:0 2px 10px rgba(0,0,0,0.1);\"><h1 style=\"color:#e74c3c;font-size:2.5em;\">{}</h1><p style=\"color:#333;font-size:1.2em;\">{}</p><p><a href=\"/\" style=\"color:#3498db;text-decoration:none;\">返回首页</a></p></div></body></html>", title, title, message);
    
    (StatusCode::OK, Html(html))
}

// 首页处理
async fn index_handler() -> impl IntoResponse {
    let html = "<html><head><title>短链接服务</title><meta charset=\"UTF-8\"></head><body><div style=\"text-align:center;background:white;padding:40px;border-radius:8px;box-shadow:0 2px 10px rgba(0,0,0,0.1);\"><h1 style=\"color:#2c3e50;\">短链接服务</h1><p style=\"color:#7f8c8d;\">请在URL后添加5位短码进行访问</p></div></body></html>";
    
    (StatusCode::OK, Html(html))
}

// 构建路由
pub fn create_router(state: AppState) -> Router {
    // 先创建带有状态的路由
    let router = Router::new()
        // 首页
        .route("/", get(index_handler))
        // 短链接跳转
        .route("/:short_key", get(redirect_handler))
        // 缓存更新API
        .route("/api/update-cache", post(update_cache_handler))
        // 错误页面
        .route("/error/:error_type", get(error_handler))
        // 添加状态
        .with_state(state.clone());
    
    // 然后添加日志中间件
    router.layer(middleware::from_fn(move |req: Request<_>, next: Next<_>| {
        let state = state.clone();
        async move {
            // 先保存需要的信息，避免借用冲突
            // 从X-Forwarded-For头获取IP地址，如果没有则使用默认值
            let ip = req.headers().get("X-Forwarded-For")
                .and_then(|v| v.to_str().ok())
                .and_then(|ip| {
                    // 处理X-Forwarded-For可能包含多个IP的情况，取第一个
                    if let Some(first_ip) = ip.split(',').next() {
                        Some(first_ip.trim().to_string())
                    } else {
                        Some(ip.to_string())
                    }
                })
                .unwrap_or_else(|| "127.0.0.1".to_string());
            let user_agent = req.headers().get("User-Agent")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("unknown")
                .to_string();
            let uri = req.uri().path().to_string();
            
            // 执行请求
            let result = next.run(req).await;
            
            // 记录短链接请求日志
            if uri.len() == 6 && uri.starts_with('/') {
                let short_key = &uri[1..];
                // 分析状态码，Redirect::to生成的是FOUND (302) 或 SEE_OTHER (303)
                // 检查重定向目标是否为错误页面
                let status = if let Some(location) = result.headers().get(axum::http::header::LOCATION) {
                    if let Ok(location_str) = location.to_str() {
                        if location_str.contains("/error/not_found") {
                            "not_found"
                        } else if location_str.contains("/error/invalid") {
                            "invalid_key"
                        } else if location_str.contains("/error/system") {
                            "error"
                        } else {
                            "success"
                        }
                    } else {
                        match result.status() {
                            StatusCode::FOUND | StatusCode::SEE_OTHER => "success",
                            StatusCode::BAD_REQUEST => "invalid_key",
                            StatusCode::NOT_FOUND => "not_found",
                            _ => "error",
                        }
                    }
                } else {
                    match result.status() {
                        StatusCode::FOUND | StatusCode::SEE_OTHER => "success",
                        StatusCode::BAD_REQUEST => "invalid_key",
                        StatusCode::NOT_FOUND => "not_found",
                        _ => "error",
                    }
                };
                
                state.logger.log(crate::logger::AccessLog {
                    timestamp: chrono::Utc::now(),
                    short_key: short_key.to_string(),
                    ip,
                    user_agent,
                    status: status.to_string(),
                    target_url: None,
                });
            }
            
            result
        }
    }))

}