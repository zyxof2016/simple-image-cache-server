use simple_image_cache_server::config::{Config, AuthMethod, AppConfig};
use simple_image_cache_server::auth::{authenticate_api_key, authenticate_jwt};
use std::sync::Arc;
use tokio;

#[tokio::test]
async fn test_api_key_only_app_with_bearer_token() {
    use simple_image_cache_server::storage::StorageManager;

    // 创建测试配置
    let mut config = Config::default();
    config.auth.jwt_secret = "test-secret-key-for-jwt-signing".to_string();
    
    // 添加只启用API Key的应用
    let app = AppConfig {
        id: "api-key-only-app".to_string(),
        api_key: "test-api-key-123".to_string(),
        name: "API Key Only App".to_string(),
        read_permission: true,
        write_permission: true,
        rate_limit: None,
        auth_methods: vec![AuthMethod::ApiKey], // 只启用API Key
        auth_enabled: true,
        jwt_ttl: 3600,  // JWT令牌生存时间（秒）
    };
    
    config.auth.apps = vec![app];

    // 创建存储管理器（同步构造）
    let storage_manager = StorageManager::new(config, None);
    
    // 创建应用状态
    let app_state = simple_image_cache_server::handlers::AppState {
        storage_manager: Arc::new(storage_manager),
        rate_limiter: simple_image_cache_server::auth::RateLimiter::new().into(),
    };

    // 测试API Key认证应该成功
    let result = authenticate_api_key(&app_state, "test-api-key-123").await;
    assert!(result.is_ok(), "API Key认证应该成功");
    
    let config_result = result.unwrap();
    assert_eq!(config_result.id, "api-key-only-app");
    
    // 测试JWT认证应该失败（因为应用不支持JWT）
    // 创建一个有效的JWT令牌，但是应用不支持JWT认证方式
    use jsonwebtoken::{encode, EncodingKey, Header};
    use simple_image_cache_server::auth::JwtClaims;
    use std::time::{SystemTime, UNIX_EPOCH};
    
    let expiration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() + 3600;
        
    let claims = JwtClaims {
        sub: "app:api-key-only-app".to_string(),
        exp: expiration as usize,
        iat: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as usize,
        app_id: "api-key-only-app".to_string(),
    };
    
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(app_state.storage_manager.config.auth.jwt_secret.as_ref()),
    ).unwrap();
    
    let result = authenticate_jwt(&app_state, &token).await;
    // 这里应该失败，因为应用只支持API Key
    assert!(result.is_err(), "JWT认证应该失败，因为应用只支持API Key");
}