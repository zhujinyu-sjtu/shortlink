use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::{RwLock, RwLockReadGuard, RwLockWriteGuard};
use crate::models::ShortLink;

pub struct ShortLinkCache {
    cache: RwLock<HashMap<String, ShortLink>>,
}

impl ShortLinkCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }
    
    /// 获取缓存的读锁
    fn read(&self) -> RwLockReadGuard<'_, HashMap<String, ShortLink>> {
        self.cache.read()
    }
    
    /// 获取缓存的写锁
    fn write(&self) -> RwLockWriteGuard<'_, HashMap<String, ShortLink>> {
        self.cache.write()
    }
    
    /// 根据短码查询短链接
    pub fn get(&self, short_key: &str) -> Option<ShortLink> {
        let cache = self.read();
        cache.get(short_key).cloned()
    }
    
    /// 添加或更新短链接到缓存
    pub fn set(&self, link: ShortLink) {
        let mut cache = self.write();
        cache.insert(link.pk.clone(), link);
    }
    
    /// 批量更新缓存（全量更新）
    pub fn update_all(&self, links: Vec<ShortLink>) {
        let mut cache = self.write();
        // 清空现有缓存
        cache.clear();
        // 添加所有新链接
        for link in links {
            if link.is_valid() {
                cache.insert(link.pk.clone(), link);
            }
        }
    }
    
    /// 获取缓存中的所有链接
    pub fn get_all(&self) -> Vec<ShortLink> {
        let cache = self.read();
        cache.values().cloned().collect()
    }
    
    /// 获取缓存大小
    pub fn size(&self) -> usize {
        let cache = self.read();
        cache.len()
    }
    
    /// 清空缓存
    pub fn clear(&self) {
        let mut cache = self.write();
        cache.clear();
    }
}

// 实现Sync + Send确保线程安全
unsafe impl Sync for ShortLinkCache {}
unsafe impl Send for ShortLinkCache {}

// 全局缓存实例（可选，用于简化使用）
pub type SharedCache = Arc<ShortLinkCache>;

pub fn create_shared_cache() -> SharedCache {
    Arc::new(ShortLinkCache::new())
}