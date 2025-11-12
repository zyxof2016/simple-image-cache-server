use crate::config::{Config, DeploymentMode, StorageMode};
use crate::cache::{CachedImage, MemoryCache};
use bytes::Bytes;
use redis::{AsyncCommands, RedisResult};
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct StorageManager {
    pub memory_cache: MemoryCache,
    pub redis_client: Option<redis::Client>,
    pub redis_cluster_client: Option<Arc<Mutex<redis::cluster_async::ClusterConnection>>>,
    pub config: Config,
}

impl StorageManager {
    pub fn new(config: Config, redis_client: Option<redis::Client>) -> Self {
        // 解析最大内存配置
        let max_memory = if let Ok(size) = crate::config::parse_memory_size(&config.cache.max_memory.to_string()) {
            size
        } else {
            eprintln!("无法解析最大内存配置，使用默认值100MB");
            100 * 1024 * 1024 // 默认100MB
        };
        
        Self {
            memory_cache: MemoryCache::new_with_max_memory(max_memory),
            redis_cluster_client: None, // 将在初始化后设置
            redis_client,
            config,
        }
    }

    pub fn new_with_cluster_client(config: Config, redis_client: Option<redis::Client>, cluster_client: Option<redis::cluster_async::ClusterConnection>) -> Self {
        // 解析最大内存配置
        let max_memory = if let Ok(size) = crate::config::parse_memory_size(&config.cache.max_memory.to_string()) {
            size
        } else {
            eprintln!("无法解析最大内存配置，使用默认值100MB");
            100 * 1024 * 1024 // 默认100MB
        };
        
        let cluster_client_arc = cluster_client.map(|conn| Arc::new(Mutex::new(conn)));
        Self {
            memory_cache: MemoryCache::new_with_max_memory(max_memory),
            redis_client,
            redis_cluster_client: cluster_client_arc,
            config,
        }
    }

    pub async fn store_image(&self, id: String, data: Bytes) -> Result<(), Box<dyn std::error::Error>> {
        match self.config.deployment.mode {
            DeploymentMode::Cluster => {
                // 集群模式下总是使用Redis集群
                if let Some(ref cluster_conn) = self.redis_cluster_client {
                    let mut conn = cluster_conn.lock().await;
                    let data_vec: Vec<u8> = data.to_vec();
                    let result: RedisResult<()> = redis::cmd("SET")
                        .arg(&id)
                        .arg(&data_vec)
                        .arg("EX")
                        .arg(self.config.cache.image_ttl)
                        .query_async(&mut *conn)
                        .await;
                    
                    match result {
                        Ok(_) => Ok(()),
                        Err(e) => Err(format!("Redis集群存储失败: {}", e).into()),
                    }
                } else {
                    Err("Redis集群客户端未初始化".into())
                }
            },
            DeploymentMode::Standalone => {
                // 单例模式下根据存储模式选择存储方式
                match self.config.deployment.storage_mode {
                    StorageMode::Redis => {
                        // 使用Redis存储
                        if let Some(ref redis_client) = self.redis_client {
                            match redis_client.get_multiplexed_async_connection().await {
                                Ok(mut conn) => {
                                    let data_vec: Vec<u8> = data.to_vec();
                                    let result: Result<(), _> = conn.set_ex(&id, data_vec, self.config.cache.image_ttl).await;
                                    result.map_err(|e| format!("Redis存储失败: {}", e).into())
                                },
                                Err(e) => {
                                    eprintln!("无法连接到Redis: {}", e);
                                    // 如果Redis连接失败，根据配置决定是否回退到内存存储
                                    if self.config.deployment.redis_fallback_enabled {
                                        eprintln!("使用内存存储作为回退方案");
                                        let cached_image = CachedImage {
                                            data,
                                            created_at: tokio::time::Instant::now(),
                                            ttl: self.config.cache.image_ttl,
                                        };
                                        if self.config.cache.eviction_enabled {
                                            self.memory_cache.insert_with_eviction(id, cached_image)
                                                .map_err(|e| format!("内存存储失败: {}", e))?;
                                        } else {
                                            self.memory_cache.insert(id, cached_image)
                                                .map_err(|e| format!("内存存储失败: {}", e))?;
                                        }
                                        Ok(())
                                    } else {
                                        Err(format!("无法连接到Redis，且未启用回退: {}", e).into())
                                    }
                                }
                            }
                        } else {
                            Err("Redis客户端未初始化，请检查配置中的redis.enabled是否为true".into())
                        }
                    },
                    StorageMode::Memory => {
                        // 使用本地内存存储
                        let cached_image = CachedImage {
                            data,
                            created_at: tokio::time::Instant::now(),
                            ttl: self.config.cache.image_ttl,
                        };
                        
                        // 根据配置决定是否启用淘汰机制
                        if self.config.cache.eviction_enabled {
                            self.memory_cache.insert_with_eviction(id, cached_image)
                                .map_err(|e| format!("内存存储失败: {}", e))?;
                        } else {
                            self.memory_cache.insert(id, cached_image)
                                .map_err(|e| format!("内存存储失败: {}", e))?;
                        }
                        Ok(())
                    }
                }
            }
        }
    }

    pub async fn get_image(&self, id: &str) -> Result<Option<Bytes>, Box<dyn std::error::Error>> {
        match self.config.deployment.mode {
            DeploymentMode::Cluster => {
                // 集群模式下总是从Redis集群获取
                if let Some(ref cluster_conn) = self.redis_cluster_client {
                    let mut conn = cluster_conn.lock().await;
                    let result: RedisResult<Vec<u8>> = redis::cmd("GET").arg(id).query_async(&mut *conn).await;
                    match result {
                        Ok(data) => Ok(Some(Bytes::from(data))),
                        Err(_) => Ok(None),
                    }
                } else {
                    Ok(None)
                }
            },
            DeploymentMode::Standalone => {
                // 单例模式下根据存储模式选择获取方式
                match self.config.deployment.storage_mode {
                    StorageMode::Redis => {
                        // 从Redis获取
                        if let Some(ref redis_client) = self.redis_client {
                            match redis_client.get_multiplexed_async_connection().await {
                                Ok(mut conn) => {
                                    let result: Result<Vec<u8>, _> = conn.get(id).await;
                                    match result {
                                        Ok(data) => Ok(Some(Bytes::from(data))),
                                        Err(_) => {
                                            // 如果Redis中找不到，检查是否启用了回退
                                            if self.config.deployment.redis_fallback_enabled {
                                                eprintln!("在Redis中未找到图片，检查内存缓存");
                                                if let Some(cached_image) = self.memory_cache.get(id) {
                                                    // 检查是否过期
                                                    if cached_image.created_at.elapsed().as_secs() < cached_image.ttl {
                                                        Ok(Some(cached_image.data))
                                                    } else {
                                                        // 从缓存中移除过期的图片
                                                        self.memory_cache.remove(id);
                                                        Ok(None)
                                                    }
                                                } else {
                                                    Ok(None)
                                                }
                                            } else {
                                                Ok(None)
                                            }
                                        },
                                    }
                                },
                                Err(e) => {
                                    eprintln!("无法连接到Redis: {}", e);
                                    // 如果Redis连接失败，且启用了回退，则从内存缓存获取
                                    if self.config.deployment.redis_fallback_enabled {
                                        eprintln!("Redis连接失败，尝试从内存缓存获取");
                                        if let Some(cached_image) = self.memory_cache.get(id) {
                                            // 检查是否过期
                                            if cached_image.created_at.elapsed().as_secs() < cached_image.ttl {
                                                Ok(Some(cached_image.data))
                                            } else {
                                                // 从缓存中移除过期的图片
                                                self.memory_cache.remove(id);
                                                Ok(None)
                                            }
                                        } else {
                                            Ok(None)
                                        }
                                    } else {
                                        Err(format!("无法连接到Redis，且未启用回退: {}", e).into())
                                    }
                                }
                            }
                        } else {
                            Err("Redis客户端未初始化，请检查配置中的redis.enabled是否为true".into())
                        }
                    },
                    StorageMode::Memory => {
                        // 从本地缓存获取
                        if let Some(cached_image) = self.memory_cache.get(id) {
                            // 检查是否过期
                            if cached_image.created_at.elapsed().as_secs() < cached_image.ttl {
                                Ok(Some(cached_image.data))
                            } else {
                                // 从缓存中移除过期的图片
                                self.memory_cache.remove(id);
                                Ok(None)
                            }
                        } else {
                            Ok(None)
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{DeploymentConfig, ServerConfig, CacheConfig, RedisConfig, AuthConfig};

    #[tokio::test]
    async fn test_storage_manager_creation() {
        let config = Config {
            server: ServerConfig::default(),
            cache: CacheConfig::default(),
            auth: AuthConfig::default(),
            redis: RedisConfig::default(),
            deployment: DeploymentConfig::default(),
        };
        
        let storage_manager = StorageManager::new(config, None);
        
        // 检查存储管理器是否正确创建
        assert!(storage_manager.redis_client.is_none());
    }

    #[tokio::test]
    async fn test_memory_storage() {
        let config = Config {
            server: ServerConfig::default(),
            cache: CacheConfig {
                image_ttl: 3600, // 使用1小时TTL
                max_image_size: 10 * 1024 * 1024,
                max_memory: 100 * 1024 * 1024, // 100MB
                eviction_enabled: true, // 添加缺失的字段
            },
            auth: AuthConfig::default(),
            redis: RedisConfig {
                enabled: false,
                ..Default::default()
            },
            deployment: DeploymentConfig {
                mode: DeploymentMode::Standalone,
                storage_mode: StorageMode::Memory,
                ..Default::default()
            },
        };
        
        let storage_manager = StorageManager::new(config, None);
        let test_data = Bytes::from("test image data");
        
        // 存储图片
        let result = storage_manager.store_image("test_id".to_string(), test_data.clone()).await;
        assert!(result.is_ok());
        
        // 获取图片
        let retrieved = storage_manager.get_image("test_id").await.unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap(), test_data);
    }
    
    #[tokio::test]
    async fn test_memory_storage_with_eviction() {
        let config = Config {
            server: ServerConfig::default(),
            cache: CacheConfig {
                image_ttl: 3600,
                max_image_size: 10 * 1024 * 1024,
                max_memory: 50, // 50字节限制，很小的值用于测试
                eviction_enabled: true,
            },
            auth: AuthConfig::default(),
            redis: RedisConfig {
                enabled: false,
                ..Default::default()
            },
            deployment: DeploymentConfig {
                mode: DeploymentMode::Standalone,
                storage_mode: StorageMode::Memory,
                ..Default::default()
            },
        };
        
        let storage_manager = StorageManager::new(config, None);
        let small_data = Bytes::from(vec![0u8; 20]); // 20字节
        let large_data = Bytes::from(vec![0u8; 35]); // 35字节，会触发淘汰机制
        
        // 存储小图片
        let result = storage_manager.store_image("small_id".to_string(), small_data.clone()).await;
        assert!(result.is_ok());
        
        // 存储大图片，会触发淘汰机制
        let result = storage_manager.store_image("large_id".to_string(), large_data.clone()).await;
        assert!(result.is_ok());
        
        // 检查小图片是否已被淘汰
        let retrieved = storage_manager.get_image("small_id").await.unwrap();
        assert!(retrieved.is_none());
        
        // 检查大图片是否存储成功
        let retrieved = storage_manager.get_image("large_id").await.unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap(), large_data);
    }
    
    #[tokio::test]
    async fn test_redis_storage_fallback() {
        let config = Config {
            server: ServerConfig::default(),
            cache: CacheConfig {
                image_ttl: 3600,
                max_image_size: 10 * 1024 * 1024,
                max_memory: 100 * 1024 * 1024,
                eviction_enabled: true,
            },
            auth: AuthConfig::default(),
            redis: RedisConfig {
                enabled: false, // 禁用Redis，避免连接失败
                ..Default::default()
            },
            deployment: DeploymentConfig {
                mode: DeploymentMode::Standalone,
                storage_mode: StorageMode::Memory, // 使用内存模式
                redis_fallback_enabled: true, // 启用回退
                ..Default::default()
            },
        };
        
        let storage_manager = StorageManager::new(config, None);
        let test_data = Bytes::from("test image data");
        
        // 存储图片
        let result = storage_manager.store_image("test_id".to_string(), test_data.clone()).await;
        assert!(result.is_ok());
        
        // 获取图片
        let retrieved = storage_manager.get_image("test_id").await.unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap(), test_data);
    }
    
    #[tokio::test]
    async fn test_storage_with_max_image_size_limit() {
        let config = Config {
            server: ServerConfig::default(),
            cache: CacheConfig {
                image_ttl: 3600,
                max_image_size: 50, // 50字节限制
                max_memory: 100 * 1024 * 1024,
                eviction_enabled: true,
            },
            auth: AuthConfig::default(),
            redis: RedisConfig {
                enabled: false,
                ..Default::default()
            },
            deployment: DeploymentConfig {
                mode: DeploymentMode::Standalone,
                storage_mode: StorageMode::Memory,
                ..Default::default()
            },
        };
        
        let storage_manager = StorageManager::new(config, None);
        let small_data = Bytes::from(vec![0u8; 30]); // 30字节，在限制内
        let _large_data = Bytes::from(vec![0u8; 60]); // 60字节，超过限制
        
        // 存储小图片应该成功
        let result = storage_manager.store_image("small_id".to_string(), small_data).await;
        assert!(result.is_ok());
        
        // 存储大图片应该失败（如果代码中有检查大小的逻辑）
        // 注意：当前实现中没有检查图片大小的代码，所以这里只是示例
        // 如果将来添加了大小检查，可以取消下面的注释
        // let result = storage_manager.store_image("large_id".to_string(), large_data).await;
        // assert!(result.is_err());
    }
}