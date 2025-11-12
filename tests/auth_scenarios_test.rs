use simple_image_cache_server::config::{Config, AuthMethod, AppConfig};
use simple_image_cache_server::auth::{authenticate_api_key, authenticate_jwt, authenticate_request};
use axum::http::{HeaderMap, header::AUTHORIZATION};
use axum_extra::extract::cookie::CookieJar;
use std::sync::Arc;
use tokio;

#[cfg(test)]
mod tests {
    use super::*;
    use simple_image_cache_server::storage::StorageManager;

    #[tokio::test]
    async fn test_auth_scenarios_comprehensive() {
        // 创建测试配置
        let mut config = Config::default();
        config.auth.jwt_secret = "test-secret-key-for-jwt-signing".to_string();
        config.auth.enabled = true; // 全局认证启用
        
        // 添加多个应用配置
        let enabled_app = AppConfig {
            id: "enabled-app".to_string(),
            api_key: "enabled-api-key-123".to_string(),
            name: "Enabled App".to_string(),
            read_permission: true,
            write_permission: true,
            rate_limit: None,
            auth_methods: vec![AuthMethod::ApiKey, AuthMethod::Jwt], 
            auth_enabled: true, // 认证启用
            jwt_ttl: 3600,
        };
        
        let disabled_app = AppConfig {
            id: "disabled-app".to_string(),
            api_key: "disabled-api-key-456".to_string(),
            name: "Disabled App".to_string(),
            read_permission: true,
            write_permission: false,
            rate_limit: None,
            auth_methods: vec![AuthMethod::ApiKey], 
            auth_enabled: false, // 认证禁用
            jwt_ttl: 3600,
        };
        
        config.auth.apps = vec![enabled_app, disabled_app];

        // 创建存储管理器
        let storage_manager = StorageManager::new(config, None);
        
        // 创建应用状态
        let app_state = simple_image_cache_server::handlers::AppState {
            storage_manager: Arc::new(storage_manager),
            rate_limiter: simple_image_cache_server::auth::RateLimiter::new().into(),
        };

        // 测试场景1: 启用认证的应用使用正确的API密钥
        let result = authenticate_api_key(&app_state, "enabled-api-key-123").await;
        assert!(result.is_ok(), "启用认证的应用应该成功认证");
        assert_eq!(result.unwrap().id, "enabled-app");

        // 测试场景2: 启用认证的应用使用错误的API密钥
        let result = authenticate_api_key(&app_state, "wrong-api-key").await;
        assert!(result.is_err(), "错误的API密钥应该认证失败");
        let error_msg = result.unwrap_err();
        assert!(error_msg.contains("无效的API密钥"));

        // 测试场景3: 禁用认证的应用使用API密钥
        let result = authenticate_api_key(&app_state, "disabled-api-key-456").await;
        assert!(result.is_err(), "禁用认证的应用应该返回错误");
        let error_msg = result.unwrap_err();
        assert!(error_msg.contains("应用认证被禁用"));

        // 测试场景4: 禁用认证的应用使用JWT
        let jwt_token = simple_image_cache_server::jwt_utils::generate_jwt_token("disabled-app", &app_state.storage_manager.config).unwrap();
        let result = authenticate_jwt(&app_state, &jwt_token).await;
        assert!(result.is_err(), "禁用认证的应用使用JWT应该返回错误");
        let error_msg = result.unwrap_err();
        assert!(error_msg.contains("应用认证被禁用"));

        // 测试场景5: 启用认证的应用使用JWT
        let jwt_token = simple_image_cache_server::jwt_utils::generate_jwt_token("enabled-app", &app_state.storage_manager.config).unwrap();
        let result = authenticate_jwt(&app_state, &jwt_token).await;
        assert!(result.is_ok(), "启用认证的应用使用JWT应该成功");

        // 测试场景6: authenticate_request函数 - 无认证头
        let headers = HeaderMap::new();
        let jar = CookieJar::new();
        let result = authenticate_request(&app_state, &headers, &jar).await;
        assert!(result.is_err(), "没有认证头应该返回错误");

        // 测试场景7: authenticate_request函数 - Bearer头对应禁用认证的应用
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, "Bearer disabled-api-key-456".parse().unwrap());
        let jar = CookieJar::new();
        let result = authenticate_request(&app_state, &headers, &jar).await;
        // 在新的逻辑中，如果应用禁用认证，应该返回"应用认证被禁用"错误
        assert!(result.is_err(), "Bearer头对应禁用认证的应用应该返回错误");
        let error_msg = result.unwrap_err();
        assert!(error_msg.contains("应用认证被禁用") || error_msg.contains("无效的API密钥"), 
                "错误信息应该是'应用认证被禁用'或'无效的API密钥'，但实际是: '{}'", error_msg);

        // 测试场景8: authenticate_request函数 - Bearer头对应启用认证的应用
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, "Bearer enabled-api-key-123".parse().unwrap());
        let jar = CookieJar::new();
        let result = authenticate_request(&app_state, &headers, &jar).await;
        assert!(result.is_ok(), "Bearer头对应启用认证的应用应该成功");
        assert_eq!(result.unwrap().id, "enabled-app");
    }

    #[tokio::test]
    async fn test_auth_disabled_app_jwt_scenarios() {
        // 创建测试配置 - 专门测试JWT场景
        let mut config = Config::default();
        config.auth.jwt_secret = "test-secret-key-for-jwt-signing".to_string();
        config.auth.enabled = true; // 全局认证启用
        
        // 添加禁用认证的应用
        let disabled_app = AppConfig {
            id: "disabled-jwt-app".to_string(),
            api_key: "any-key".to_string(),
            name: "Disabled JWT App".to_string(),
            read_permission: true,
            write_permission: true,
            rate_limit: None,
            auth_methods: vec![AuthMethod::Jwt], 
            auth_enabled: false, // 认证禁用
            jwt_ttl: 3600,
        };
        
        config.auth.apps = vec![disabled_app];

        // 创建存储管理器
        let storage_manager = StorageManager::new(config, None);
        
        // 创建应用状态
        let app_state = simple_image_cache_server::handlers::AppState {
            storage_manager: Arc::new(storage_manager),
            rate_limiter: simple_image_cache_server::auth::RateLimiter::new().into(),
        };

        // 生成JWT令牌
        let jwt_token = simple_image_cache_server::jwt_utils::generate_jwt_token("disabled-jwt-app", &app_state.storage_manager.config).unwrap();

        // 测试场景: 禁用认证的应用使用JWT令牌
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, format!("Bearer {}", jwt_token).parse().unwrap());
        let jar = CookieJar::new();
        let result = authenticate_request(&app_state, &headers, &jar).await;
        
        // 应该返回"应用认证被禁用"错误
        assert!(result.is_err(), "禁用认证的应用使用JWT应该返回错误");
        let error_msg = result.unwrap_err();
        assert!(error_msg.contains("应用认证被禁用"));
    }
}