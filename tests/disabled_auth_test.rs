use simple_image_cache_server::config::{Config, AuthMethod, AppConfig};

#[cfg(test)]
mod tests {
    use super::*;
    use simple_image_cache_server::auth::authenticate_api_key;
    use std::sync::Arc;
    use tokio;

    #[tokio::test]
    async fn test_app_with_disabled_auth() {
        use simple_image_cache_server::storage::StorageManager;

        // 创建测试配置
        let mut config = Config::default();
        config.auth.jwt_secret = "test-secret-key-for-jwt-signing".to_string();
        config.auth.enabled = true; // 全局认证启用
        
        // 添加禁用认证的应用
        let app = AppConfig {
            id: "disabled-auth-app".to_string(),
            api_key: "test-api-key-123".to_string(),
            name: "Disabled Auth App".to_string(),
            read_permission: true,
            write_permission: true,
            rate_limit: None,
            auth_methods: vec![AuthMethod::ApiKey], 
            auth_enabled: false, // 认证被禁用
            jwt_ttl: 3600,
        };
        
        config.auth.apps = vec![app];

        // 创建存储管理器
        let storage_manager = StorageManager::new(config, None);
        
        // 创建应用状态
        let app_state = simple_image_cache_server::handlers::AppState {
            storage_manager: Arc::new(storage_manager),
            rate_limiter: simple_image_cache_server::auth::RateLimiter::new().into(),
        };

        // 测试API Key认证应该返回"应用认证被禁用"错误
        let result = authenticate_api_key(&app_state, "test-api-key-123").await;
        assert!(result.is_err(), "API Key认证应该失败，因为应用认证被用认证被禁用");
        
        // 检查错误信息
        let error_msg = result.unwrap_err();
        assert!(error_msg.contains("应用认证被禁用"), "错误信息应该是'应用认证被禁用'");
    }
}