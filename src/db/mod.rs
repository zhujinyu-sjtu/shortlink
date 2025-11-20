use sqlx::mysql::MySqlPoolOptions;
use sqlx::MySqlPool;
use sqlx::Row;
use crate::models::ShortLink;
use std::sync::Arc;

pub struct Database {
    pool: Arc<MySqlPool>,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        // 打印数据库连接信息，方便调试
        println!("[数据库连接] 正在连接到数据库: {}", database_url);
        
        let pool = MySqlPoolOptions::new()
            .max_connections(10)
            .connect(database_url)
            .await?;
        
        println!("[数据库连接] 连接成功!");
        
        Ok(Self {
            pool: Arc::new(pool),
        })
    }
    
    pub async fn get_short_link(&self, short_key: &str) -> Result<Option<ShortLink>, sqlx::Error> {
        // 使用query而不是query_as，并手动映射结果
        // 在SQL中将DATETIME直接转换为字符串
        let result = sqlx::query("SELECT pk, url, CAST(add_time AS CHAR) as add_time, add_user, title, flag FROM shortlink WHERE pk = ? AND flag = 1")
            .bind(short_key)
            .fetch_optional(&*self.pool)
            .await?;
        
        // 手动映射结果
        match result {
            Some(row) => {
                let pk: String = row.get::<String, usize>(0);
                let url: String = row.get::<String, usize>(1);
                let add_time: String = row.get::<String, usize>(2);
                let add_user: String = row.get::<String, usize>(3);
                let title: String = row.get::<String, usize>(4);
                
                // 灵活处理flag字段，根据实际类型进行转换
                let flag = match row.try_get::<bool, usize>(5) {
                    Ok(b) => b as u8,
                    Err(_) => match row.try_get::<i64, usize>(5) {
                        Ok(i) => i as u8,
                        Err(_) => match row.try_get::<String, usize>(5) {
                            Ok(s) => s.parse::<u8>().unwrap_or(0),
                            Err(_) => 0
                        }
                    }
                };
                
                Ok(Some(ShortLink {
                    pk,
                    url,
                    add_time,
                    add_user,
                    title,
                    flag,
                }))
            },
            None => Ok(None)
        }
    }
    
    pub async fn load_all_short_links(&self) -> Result<Vec<ShortLink>, sqlx::Error> {
        // 使用query而不是query_as，并手动映射结果
        // 在SQL中将DATETIME直接转换为字符串
        let results = sqlx::query("SELECT pk, url, CAST(add_time AS CHAR) as add_time, add_user, title, flag FROM shortlink WHERE flag = 1")
            .fetch_all(&*self.pool)
            .await?;
        
        // 手动映射结果
        let mut links = Vec::new();
        for row in results {
            let pk: String = row.get::<String, usize>(0);
            let url: String = row.get::<String, usize>(1);
            let add_time: String = row.get::<String, usize>(2);
            let add_user: String = row.get::<String, usize>(3);
            let title: String = row.get::<String, usize>(4);
            
            // 灵活处理flag字段，根据实际类型进行转换
            let flag = match row.try_get::<bool, usize>(5) {
                Ok(b) => b as u8,
                Err(_) => match row.try_get::<i64, usize>(5) {
                    Ok(i) => i as u8,
                    Err(_) => match row.try_get::<String, usize>(5) {
                        Ok(s) => s.parse::<u8>().unwrap_or(0),
                        Err(_) => 0
                    }
                }
            };
            
            links.push(ShortLink {
                pk,
                url,
                add_time,
                add_user,
                title,
                flag,
            });
        }
        
        Ok(links)
    }
    
    pub async fn add_short_link(&self, link: &ShortLink) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO shortlink (pk, url, add_time, add_user, title, flag)
            VALUES (?, ?, ?, ?, ?, ?)
            ON DUPLICATE KEY UPDATE
                url = VALUES(url),
                add_time = VALUES(add_time),
                add_user = VALUES(add_user),
                title = VALUES(title),
                flag = VALUES(flag)"
        )
        .bind(link.pk.clone())
        .bind(link.url.clone())
        .bind(link.add_time.clone())
        .bind(link.add_user.clone())
        .bind(link.title.clone())
        .bind(link.flag)
        .execute(&*self.pool)
        .await?;
        
        Ok(())
    }
}