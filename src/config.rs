use serde::{Deserialize, Deserializer, Serialize};
use std::fs;
use std::path::Path;
use std::env;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub cache: CacheConfig,
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default)]
    pub redis: RedisConfig,
    #[serde(default)]
    pub deployment: DeploymentConfig,
}

impl Config {
    pub fn from_file() -> Result<Config, Box<dyn std::error::Error>> {
        Self::from_file_path("config.toml")
    }
    
    pub fn from_file_path(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
        // 尝试加载.env文件，使用项目根目录的.env文件
        let env_path = Path::new(".env");
        match dotenv::from_path(env_path) {
            Ok(_) => println!("从 {} 加载环境变量", env_path.display()),
            Err(e) => {
                println!("加载.env文件失败: {}，尝试使用dotenv()默认方式", e);
                // 如果指定路径失败，尝试使用默认方式
                match dotenv::dotenv() {
                    Ok(path) => println!("从 {:?} 加载环境变量", path),
                    Err(e) => println!("未找到.env文件或加载失败: {}，继续使用系统环境变量", e),
                }
            }
        }

        let config_path = path;
        let mut config = if Path::new(config_path).exists() {
            let contents = fs::read_to_string(config_path)?;
            let config: Config = toml::from_str(&contents)?;
            config
        } else {
            // 如果配置文件不存在，使用默认配置
            Config::default()
        };

        // 从环境变量中覆盖敏感配置
        config.override_with_env_vars();
        Ok(config)
    }

    fn override_with_env_vars(&mut self) {
        // 覆盖Redis URL（优先级最高）
        if let Ok(redis_url) = env::var("REDIS_URL") {
            self.redis.url = redis_url;
        } else {
            // 如果没有REDIS_URL环境变量，则尝试从REDIS_PASSWORD构建URL
            if let Ok(redis_password) = env::var("REDIS_PASSWORD") {
                self.redis.password = Some(redis_password.clone());
                // 如果默认URL中没有密码，则添加密码
                if !self.redis.url.contains("@") {
                    self.redis.url = self.redis.url.replace(
                        "redis://",
                        &format!("redis://:{}@", redis_password)
                    );
                }
            }
        }

        // 覆盖API密钥
        for (_i, app) in self.auth.apps.iter_mut().enumerate() {
            let env_key = format!("API_KEY_{}", app.id.to_uppercase().replace("-", "_"));
            if let Ok(api_key) = env::var(&env_key) {
                app.api_key = api_key;
            }
        }

        // 覆盖JWT密钥
        if let Ok(jwt_secret) = env::var("JWT_SECRET") {
            self.auth.jwt_secret = jwt_secret;
        }

        // 覆盖服务器端口
        if let Ok(port) = env::var("SERVER_PORT") {
            if let Ok(port_num) = port.parse::<u16>() {
                self.server.port = port_num;
            }
        }

        // 覆盖Redis数据库编号
        if let Ok(redis_db) = env::var("REDIS_DB") {
            if let Ok(db_num) = redis_db.parse::<i64>() {
                self.redis.db = db_num;
            }
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            cache: CacheConfig::default(),
            auth: AuthConfig::default(),
            redis: RedisConfig::default(),
            deployment: DeploymentConfig::default(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ServerConfig {
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_worker_threads")]
    pub worker_threads: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct CacheConfig {
    #[serde(default = "default_max_image_size", deserialize_with = "deserialize_memory_size")]
    pub max_image_size: usize,
    #[serde(default = "default_image_ttl")]
    pub image_ttl: u64,
    #[serde(default = "default_max_memory", deserialize_with = "deserialize_memory_size")]
    pub max_memory: usize,
    #[serde(default = "default_eviction_enabled")]
    pub eviction_enabled: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct AuthConfig {
    #[serde(default = "default_auth_enabled")]
    pub enabled: bool,
    #[serde(default = "default_default_app_id")]
    pub default_app_id: String,
    #[serde(default = "default_rate_limit")]
    pub rate_limit: u32,
    #[serde(default = "default_jwt_secret")]
    pub jwt_secret: String,
    #[serde(default)]
    pub apps: Vec<AppConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct AppConfig {
    pub id: String,
    pub api_key: String,
    pub name: String,
    #[serde(default = "default_read_permission")]
    pub read_permission: bool,
    #[serde(default = "default_write_permission")]
    pub write_permission: bool,
    #[serde(default = "default_rate_limit_per_app")]
    pub rate_limit: Option<u32>,
    #[serde(default)]
    pub auth_methods: Vec<AuthMethod>,
    #[serde(default = "default_auth_enabled")]
    pub auth_enabled: bool,
    #[serde(default = "default_jwt_ttl")]
    pub jwt_ttl: u64,  // JWT令牌的生存时间（秒）
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum AuthMethod {
    #[serde(rename = "api_key")]
    ApiKey,
    #[serde(rename = "jwt")]
    Jwt,
    #[serde(rename = "oauth2")]
    OAuth2,
    #[serde(rename = "ip_whitelist")]
    IpWhitelist,
}

impl Default for AuthMethod {
    fn default() -> Self {
        AuthMethod::ApiKey
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AuthPermission {
    pub read: bool,
    pub write: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct RedisConfig {
    #[serde(default = "default_redis_url")]
    pub url: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default = "default_redis_db")]
    pub db: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum StorageMode {
    #[serde(rename = "memory")]
    Memory,
    #[serde(rename = "redis")]
    Redis,
}

impl Default for StorageMode {
    fn default() -> Self {
        StorageMode::Memory
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct DeploymentConfig {
    #[serde(default = "default_deployment_mode")]
    pub mode: DeploymentMode,
    #[serde(default)]
    pub storage_mode: StorageMode,
    #[serde(default)]
    pub cluster_nodes: Vec<String>,
    #[serde(default)]
    pub redis_fallback_enabled: bool,
}

impl DeploymentConfig {
    pub fn redis_fallback_enabled(&self) -> bool {
        self.redis_fallback_enabled
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum DeploymentMode {
    #[serde(rename = "standalone")]
    Standalone,
    #[serde(rename = "cluster")]
    Cluster,
}

impl Default for DeploymentMode {
    fn default() -> Self {
        DeploymentMode::Standalone
    }
}

// 默认值函数
pub fn default_port() -> u16 { 3001 }
pub fn default_worker_threads() -> usize { 
    std::cmp::max(1, num_cpus::get())
}
pub fn default_max_image_size() -> usize { 10 * 1024 * 1024 } // 10MB
pub fn default_image_ttl() -> u64 { 3600 } // 1小时
pub fn default_max_memory() -> usize { 100 * 1024 * 1024 } // 100MB
pub fn default_eviction_enabled() -> bool { true } // 默认开启淘汰机制
pub fn default_auth_enabled() -> bool { true } // 默认开启认证
pub fn default_default_app_id() -> String { "default".to_string() } // 默认应用ID
pub fn default_rate_limit() -> u32 { 1000 } // 默认每小时请求限制
pub fn default_jwt_secret() -> String { 
    std::env::var("JWT_SECRET").unwrap_or_else(|_| "your-super-secret-jwt-token-with-32-chars-min".to_string()) 
} // JWT密钥默认值
pub fn default_jwt_ttl() -> u64 { 3600 } // 默认JWT令牌生存时间，1小时
pub fn default_read_permission() -> bool { true } // 默认读权限
pub fn default_write_permission() -> bool { true } // 默认写权限
pub fn default_rate_limit_per_app() -> Option<u32> { None } // 默认使用全局速率限制
pub fn default_redis_url() -> String { "redis://127.0.0.1/".to_string() }
pub fn default_redis_db() -> i64 { 0 }
pub fn default_deployment_mode() -> DeploymentMode { DeploymentMode::Standalone }

// 用于解析带单位的内存大小字符串
pub fn parse_memory_size(size_str: &str) -> Result<usize, String> {
    let size_str = size_str.trim();
    
    if size_str.is_empty() {
        return Err("内存大小字符串为空".to_string());
    }
    
    // 检查是否以数字结尾
    let last_char = size_str.chars().last().unwrap();
    if last_char.is_ascii_digit() {
        // 纯数字，假设为字节
        return size_str.parse::<usize>().map_err(|e| format!("无法解析数字: {}", e));
    }
    
    // 分离数字部分和单位部分
    let (number_str, unit) = size_str.split_at(size_str.len() - 1);
    let number = number_str.parse::<usize>().map_err(|e| format!("无法解析数字: {}", e))?;
    
    match unit.to_uppercase().as_str() {
        "K" => Ok(number * 1024), // KB
        "M" => Ok(number * 1024 * 1024), // MB
        "G" => Ok(number * 1024 * 1024 * 1024), // GB
        _ => Err(format!("不支持的单位: {}", unit)),
    }
}

// 反序列化函数，用于处理带单位的内存大小
pub fn deserialize_memory_size<'de, D>(deserializer: D) -> Result<usize, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    parse_memory_size(&s).map_err(serde::de::Error::custom)
}