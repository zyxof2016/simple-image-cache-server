use bytes::Bytes;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, RwLock};
use tokio::time::Instant;

// 图片缓存项
#[derive(Clone)]
pub struct CachedImage {
    pub data: Bytes,
    pub created_at: Instant,
    pub ttl: u64,
}

// 缓存项，用于记录插入顺序
struct CacheEntry {
    id: String,
}

// 内存缓存管理器
pub struct MemoryCache {
    cache: Arc<RwLock<HashMap<String, CachedImage>>>,
    max_memory: usize,
    current_memory: Arc<RwLock<usize>>,
    insertion_order: Arc<RwLock<VecDeque<CacheEntry>>>, // 记录插入顺序，用于实现LRU淘汰
}

impl MemoryCache {
    pub fn new_with_max_memory(max_memory: usize) -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            max_memory,
            current_memory: Arc::new(RwLock::new(0)),
            insertion_order: Arc::new(RwLock::new(VecDeque::new())),
        }
    }

    pub fn new() -> Self {
        Self::new_with_max_memory(100 * 1024 * 1024) // 默认100MB
    }

    pub fn insert(&self, id: String, image: CachedImage) -> Result<(), String> {
        let image_size = image.data.len();
        
        // 检查是否会超过最大内存限制
        {
            let current_mem = self.current_memory.read().unwrap();
            if *current_mem + image_size > self.max_memory {
                return Err("内存不足，无法插入新图片".to_string());
            }
        }
        
        let mut cache = self.cache.write().unwrap();
        let mut current_mem = self.current_memory.write().unwrap();
        
        // 如果键已存在，先减去旧值的大小
        if let Some(old_image) = cache.get(&id) {
            *current_mem -= old_image.data.len();
        }
        
        // 插入新值并更新内存使用量
        cache.insert(id.clone(), image);
        *current_mem += image_size;
        
        // 记录插入顺序
        self.insertion_order.write().unwrap().push_back(CacheEntry {
            id: id.clone(),
        });
        
        Ok(())
    }

    // 带有淘汰机制的插入方法
    pub fn insert_with_eviction(&self, id: String, image: CachedImage) -> Result<(), String> {
        let image_size = image.data.len();
        
        let mut cache = self.cache.write().unwrap();
        let mut current_mem = self.current_memory.write().unwrap();
        let mut insertion_order = self.insertion_order.write().unwrap();
        
        // 如果键已存在，先减去旧值的大小
        if let Some(old_image) = cache.get(&id) {
            *current_mem -= old_image.data.len();
        }
        
        // 检查是否会超过最大内存限制
        let mut total_memory_after_insertion = *current_mem + image_size;
        
        // 如果超出内存限制，执行淘汰机制
        while total_memory_after_insertion > self.max_memory && !insertion_order.is_empty() {
            // 获取最早插入的项目
            if let Some(oldest_entry) = insertion_order.pop_front() {
                if let Some(removed_image) = cache.remove(&oldest_entry.id) {
                    *current_mem -= removed_image.data.len();
                    total_memory_after_insertion -= removed_image.data.len();
                    println!("淘汰了图片: {}, 大小: {} 字节", oldest_entry.id, removed_image.data.len());
                }
            } else {
                break; // 如果没有更多项目可淘汰，跳出循环
            }
        }
        
        // 检查是否仍然超出内存限制
        if total_memory_after_insertion > self.max_memory {
            return Err("即使淘汰了所有早期数据，内存仍然不足".to_string());
        }
        
        // 插入新值并更新内存使用量
        cache.insert(id.clone(), image);
        *current_mem += image_size;
        
        // 记录插入顺序
        insertion_order.push_back(CacheEntry {
            id: id.clone(),
        });
        
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<CachedImage> {
        let cache = self.cache.read().unwrap();
        cache.get(id).cloned()
    }

    pub fn remove(&self, id: &str) -> bool {
        let mut cache = self.cache.write().unwrap();
        let mut current_mem = self.current_memory.write().unwrap();
        let mut insertion_order = self.insertion_order.write().unwrap();
        
        if let Some(image) = cache.remove(id) {
            *current_mem -= image.data.len();
            
            // 从插入顺序中移除对应的条目
            insertion_order.retain(|entry| entry.id != id);
            
            true
        } else {
            false
        }
    }

    pub fn cleanup_expired(&self) {
        let mut cache_write = self.cache.write().unwrap();
        let mut current_mem = self.current_memory.write().unwrap();
        let mut insertion_order = self.insertion_order.write().unwrap();
        let initial_count = cache_write.len();
        let initial_memory = *current_mem;
        let now = Instant::now();
        
        // 创建一个需要移除的键列表
        let mut expired_keys = Vec::new();
        for (key, image) in cache_write.iter() {
            if now.duration_since(image.created_at).as_secs() >= image.ttl {
                expired_keys.push(key.clone());
            }
        }
        
        // 从缓存和插入顺序中移除过期项
        for key in &expired_keys {
            if let Some(image) = cache_write.remove(key) {
                *current_mem -= image.data.len();
            }
        }
        
        insertion_order.retain(|entry| !expired_keys.contains(&entry.id));
        
        let removed_count = initial_count - cache_write.len();
        let freed_memory = initial_memory - *current_mem;
        if removed_count > 0 {
            println!("清理了 {} 个过期的图片，释放了 {} 字节内存，当前缓存大小: {}，当前内存使用: {}", 
                     removed_count, freed_memory, cache_write.len(), *current_mem);
        }
    }
    
    // 获取当前内存使用情况
    pub fn get_memory_usage(&self) -> usize {
        let current_mem = self.current_memory.read().unwrap();
        *current_mem
    }
    
    // 获取最大内存限制
    pub fn get_max_memory(&self) -> usize {
        self.max_memory
    }
    
    // 获取当前缓存大小
    pub fn get_cache_size(&self) -> usize {
        let cache = self.cache.read().unwrap();
        cache.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_cache_insert_and_get() {
        let cache = MemoryCache::new();
        let data = Bytes::from("test_data");
        let image = CachedImage {
            data: data.clone(),
            created_at: Instant::now(),
            ttl: 3600,
        };
        
        cache.insert("test_id".to_string(), image.clone()).unwrap();
        let retrieved = cache.get("test_id").unwrap();
        
        assert_eq!(retrieved.data, data);
    }

    #[test]
    fn test_memory_cache_remove() {
        let cache = MemoryCache::new();
        let data = Bytes::from("test_data");
        let image = CachedImage {
            data: data.clone(),
            created_at: Instant::now(),
            ttl: 3600,
        };
        
        cache.insert("test_id".to_string(), image).unwrap();
        assert!(cache.remove("test_id"));
        assert!(!cache.remove("nonexistent_id"));
    }

    #[test]
    fn test_memory_cache_get_nonexistent() {
        let cache = MemoryCache::new();
        assert!(cache.get("nonexistent_id").is_none());
    }
    
    #[test]
    fn test_memory_cache_with_max_memory() {
        let cache = MemoryCache::new_with_max_memory(100); // 100字节限制
        // 创建一个超过100字节的测试数据
        let data = Bytes::from(vec![0u8; 101]); // 创建101字节的数据
        let image = CachedImage {
            data: data.clone(),
            created_at: Instant::now(),
            ttl: 3600,
        };
        
        // 应该不会插入，因为超过内存限制
        let result = cache.insert("test_id".to_string(), image.clone());
        assert!(result.is_err()); // 确保插入失败
        assert!(cache.get("test_id").is_none());
    }
    
    #[test]
    fn test_memory_cache_exact_memory_limit() {
        let cache = MemoryCache::new_with_max_memory(100); // 100字节限制
        // 创建一个正好等于100字节的测试数据
        let data = Bytes::from(vec![0u8; 100]); // 创建100字节的数据
        let image = CachedImage {
            data: data.clone(),
            created_at: Instant::now(),
            ttl: 3600,
        };
        
        // 应该可以插入，因为正好等于内存限制
        let result = cache.insert("test_id".to_string(), image.clone());
        assert!(result.is_ok()); // 确保插入成功
        assert!(cache.get("test_id").is_some());
    }
    
    #[test]
    fn test_memory_cache_ttl_expiration() {
        let cache = MemoryCache::new();
        let data = Bytes::from("test_data");
        let image = CachedImage {
            data: data.clone(),
            created_at: Instant::now(),
            ttl: 1, // 1秒TTL
        };
        
        cache.insert("test_id".to_string(), image.clone()).unwrap();
        assert!(cache.get("test_id").is_some());
        
        // 手动修改创建时间来模拟过期
        // 由于无法直接修改创建时间，我们测试清理过期项功能
        cache.cleanup_expired(); // 此时图片还未过期
        assert!(cache.get("test_id").is_some());
        
        // 通过插入一个TTL为0的图片来测试立即过期
        let expired_image = CachedImage {
            data: data.clone(),
            created_at: Instant::now() - std::time::Duration::from_secs(1),
            ttl: 0, // 0秒TTL，立即过期
        };
        
        cache.insert("expired_id".to_string(), expired_image).unwrap();
        cache.cleanup_expired(); // 清理过期项
        assert!(cache.get("expired_id").is_none()); // 应该已被清理
    }
    
    #[test]
    fn test_memory_cache_concurrent_access() {
        use std::sync::Arc;
        use std::thread;
        
        let cache = Arc::new(MemoryCache::new_with_max_memory(1000));
        
        // 创建多个线程同时访问缓存
        let mut handles = vec![];
        for i in 0..5 {
            let cache_clone = Arc::clone(&cache);
            let handle = thread::spawn(move || {
                let data = Bytes::from(format!("test_data_{}", i));
                let image = CachedImage {
                    data: data.clone(),
                    created_at: Instant::now(),
                    ttl: 3600,
                };
                
                let key = format!("key_{}", i);
                assert!(cache_clone.insert(key.clone(), image).is_ok());
                assert!(cache_clone.get(&key).is_some());
            });
            handles.push(handle);
        }
        
        for handle in handles {
            handle.join().unwrap();
        }
        
        // 验证所有数据都已正确插入
        for i in 0..5 {
            let key = format!("key_{}", i);
            assert!(cache.get(&key).is_some());
        }
    }
}

impl Default for MemoryCache {
    fn default() -> Self {
        Self::new()
    }
}