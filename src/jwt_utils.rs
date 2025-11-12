use crate::auth::JwtClaims;
use crate::config::Config;
use jsonwebtoken::{encode, EncodingKey, Header};

pub fn generate_jwt_token(app_id: &str, config: &Config) -> Result<String, jsonwebtoken::errors::Error> {
    use std::time::{SystemTime, UNIX_EPOCH};
    
    // 查找应用配置以获取JWT TTL
    let jwt_ttl = config.auth.apps.iter()
        .find(|app| app.id == app_id)
        .map(|app| app.jwt_ttl)
        .unwrap_or_else(|| 3600); // 默认1小时
    
    let expiration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() + jwt_ttl; // 使用配置的TTL

    let claims = JwtClaims {
        sub: format!("app:{}", app_id),
        exp: expiration as usize,
        iat: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as usize,
        app_id: app_id.to_string(),
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.auth.jwt_secret.as_ref()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[tokio::test]
    async fn test_generate_jwt_token() {
        let config = Config::default();
        let token = generate_jwt_token("test-app", &config);
        assert!(token.is_ok());
        
        let token_str = token.unwrap();
        assert!(!token_str.is_empty());
    }
}