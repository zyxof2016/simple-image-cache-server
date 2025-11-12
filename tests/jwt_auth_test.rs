// 测试JWT认证功能
#[cfg(test)]
mod tests {
    use simple_image_cache_server::config::{Config, AuthMethod, AppConfig};
    use simple_image_cache_server::auth::{JwtClaims};
    use simple_image_cache_server::jwt_utils::generate_jwt_token;
    use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn test_jwt_generation_and_validation() {
        // 创建测试配置
        let mut config = Config::default();
        config.auth.jwt_secret = "test-jwt-secret-32-chars-minimum".to_string();
        
        // 添加测试应用
        let app = AppConfig {
            id: "test-app".to_string(),
            api_key: "test-api-key".to_string(),
            name: "Test App".to_string(),
            read_permission: true,
            write_permission: true,
            rate_limit: None,
            auth_methods: vec![AuthMethod::Jwt],
            auth_enabled: true,
            jwt_ttl: 3600,  // JWT令牌生存时间（秒）
        };
        
        config.auth.apps = vec![app];

        // 生成JWT令牌
        let token = generate_jwt_token("test-app", &config).unwrap();
        assert!(!token.is_empty());

        // 验证JWT令牌
        let token_data = decode::<JwtClaims>(
            &token,
            &DecodingKey::from_secret(config.auth.jwt_secret.as_ref()),
            &Validation::new(Algorithm::HS256),
        ).unwrap();

        assert_eq!(token_data.claims.app_id, "test-app");
        assert_eq!(token_data.claims.sub, "app:test-app");
        
        // 检查时间戳是否合理
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as usize;
        assert!(token_data.claims.iat <= now);
        assert!(token_data.claims.exp > now);
    }

    #[test]
    fn test_jwt_with_different_apps() {
        let mut config = Config::default();
        config.auth.jwt_secret = "test-jwt-secret-32-chars-minimum".to_string();
        
        // 添加多个测试应用
        let app1 = AppConfig {
            id: "app1".to_string(),
            api_key: "key1".to_string(),
            name: "App 1".to_string(),
            read_permission: true,
            write_permission: true,
            rate_limit: None,
            auth_methods: vec![AuthMethod::Jwt],
            auth_enabled: true,
            jwt_ttl: 3600,  // JWT令牌生存时间（秒）
        };
        
        let app2 = AppConfig {
            id: "app2".to_string(),
            api_key: "key2".to_string(),
            name: "App 2".to_string(),
            read_permission: false, // 只读权限
            write_permission: false,
            rate_limit: None,
            auth_methods: vec![AuthMethod::Jwt],
            auth_enabled: true,
            jwt_ttl: 7200,  // JWT令牌生存时间（秒）
        };
        
        config.auth.apps = vec![app1, app2];

        // 为不同应用生成JWT令牌
        let token1 = generate_jwt_token("app1", &config).unwrap();
        let token2 = generate_jwt_token("app2", &config).unwrap();
        
        // 验证两个令牌不同
        assert_ne!(token1, token2);

        // 验证令牌包含正确的应用ID
        let token_data1 = decode::<JwtClaims>(
            &token1,
            &DecodingKey::from_secret(config.auth.jwt_secret.as_ref()),
            &Validation::new(Algorithm::HS256),
        ).unwrap();
        
        let token_data2 = decode::<JwtClaims>(
            &token2,
            &DecodingKey::from_secret(config.auth.jwt_secret.as_ref()),
            &Validation::new(Algorithm::HS256),
        ).unwrap();

        assert_eq!(token_data1.claims.app_id, "app1");
        assert_eq!(token_data2.claims.app_id, "app2");
    }
}