use axum::{
    async_trait,
    extract::{FromRequestParts, State},
    http::{header::AUTHORIZATION, request::Parts, HeaderMap, StatusCode, Request, Response},
    middleware::Next,
    body::Body,
};
use serde::{Deserialize, Serialize};
use axum_extra::extract::cookie::CookieJar;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use crate::handlers::AppState;
use crate::config::AuthMethod;
use serde_json;
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};

#[derive(Debug, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: String,  // Subject (user/app identifier)
    pub exp: usize,   // Expiration time
    pub iat: usize,   // Issued at
    pub app_id: String, // Associated app ID
}

#[derive(Debug, Clone)]
pub struct AuthPermission {
    pub read: bool,
    pub write: bool,
}

#[derive(Debug, Clone)]
pub struct AuthenticatedApp {
    pub id: String,
    pub name: String,
    pub permission: AuthPermission,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

pub struct AuthExtractor(pub AuthenticatedApp);

#[async_trait]
impl<S> FromRequestParts<S> for AuthExtractor
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let app = parts.extensions.get::<AuthenticatedApp>().ok_or(StatusCode::UNAUTHORIZED)?;
        Ok(AuthExtractor(app.clone()))
    }
}

// 认证中间件
pub async fn auth_middleware(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    _remote_addr: axum::extract::ConnectInfo<std::net::SocketAddr>,
    mut req: Request<Body>,
    next: Next,
) -> Response<Body> {
    // 检查认证是否已启用
    if !state.storage_manager.config.auth.enabled {
        return next.run(req).await;
    }

    // 检查是否有认证头信息
    if has_auth_header(&headers, &jar) {
        // 有认证头信息，尝试认证
        let auth_result = authenticate_request(&state, &headers, &jar).await;

        match auth_result {
            Ok(app_config) => {
                // 确定要使用的速率限制（应用特定或全局）
                let rate_limit = app_config.rate_limit.unwrap_or(state.storage_manager.config.auth.rate_limit);

                // 检查速率限制
                if (state.rate_limiter.check_rate_limit(&app_config.id, rate_limit).await).is_err() {
                    let error_response = ErrorResponse { 
                        error: "请求过于频繁，请稍后重试".to_string() 
                    };
                    let json = serde_json::to_string(&error_response).unwrap();
                    return Response::builder()
                        .status(StatusCode::TOO_MANY_REQUESTS)
                        .header("Content-Type", "application/json")
                        .body(Body::from(json))
                        .unwrap();
                }

                // 创建认证的应用信息
                let authenticated_app = AuthenticatedApp {
                    id: app_config.id.clone(),
                    name: app_config.name.clone(),
                    permission: AuthPermission {
                        read: app_config.read_permission,
                        write: app_config.write_permission,
                    },
                };

                // 将认证信息添加到请求扩展中
                req.extensions_mut().insert(authenticated_app);

                next.run(req).await
            }
            Err(error_msg) => {
                // 如果错误是"应用认证被禁用"，则跳过认证
                if error_msg.contains("应用认证被禁用") {
                    // 创建认证的应用信息（即使认证被禁用）
                    // 需要从原始认证失败中提取应用信息
                    if let Some(token) = extract_token_from_headers(&headers) {
                        if let Some(app_config) = find_app_by_api_key(&state, &token) {
                            if !app_config.auth_enabled {
                                let authenticated_app = AuthenticatedApp {
                                    id: app_config.id.clone(),
                                    name: app_config.name.clone(),
                                    permission: AuthPermission {
                                        read: app_config.read_permission,
                                        write: app_config.write_permission,
                                    },
                                };
                                
                                req.extensions_mut().insert(authenticated_app);
                                return next.run(req).await;
                            }
                        }
                    }
                    
                    return next.run(req).await;
                }
                
                eprintln!("认证错误: {}", error_msg); // 添加调试信息
                let error_response = ErrorResponse { 
                    error: error_msg 
                };
                let json = serde_json::to_string(&error_response).unwrap();
                Response::builder()
                    .status(StatusCode::UNAUTHORIZED)
                    .header("Content-Type", "application/json")
                    .body(Body::from(json))
                    .unwrap()
            }
        }
    } else {
        // 没有认证头信息，检查是否是针对禁用认证的应用
        let app_id = extract_app_id_from_request(&req);
        
        // 检查该应用是否禁用了认证
        let app_disabled_auth = state.storage_manager.config.auth.apps
            .iter()
            .any(|app| app.id == app_id && !app.auth_enabled);
        
        if app_disabled_auth {
            // 创建默认的认证信息
            let authenticated_app = create_default_auth_app(&state, &app_id);
            req.extensions_mut().insert(authenticated_app);
            next.run(req).await
        } else {
            // 应用启用了认证但没有提供认证信息，返回401和错误信息
            let error_response = ErrorResponse { 
                error: "认证失败：未提供有效的认证信息".to_string() 
            };
            let json = serde_json::to_string(&error_response).unwrap();
            Response::builder()
                .status(StatusCode::UNAUTHORIZED)
                .header("Content-Type", "application/json")
                .body(Body::from(json))
                .unwrap()
        }
    }
}

// 检查请求是否包含认证头信息
fn has_auth_header(headers: &HeaderMap, jar: &CookieJar) -> bool {
    // 检查Authorization头
    if let Some(auth_header) = headers.get(AUTHORIZATION) {
        if let Ok(auth_str) = auth_header.to_str() {
            // 检查是否包含Bearer或ApiKey前缀
            if auth_str.starts_with("Bearer ") || auth_str.starts_with("ApiKey ") {
                return true;
            }
        }
    }

    // 检查X-API-Key头
    if headers.get("X-API-Key").is_some() {
        return true;
    }

    // 检查Cookie中的api_key
    if jar.get("api_key").is_some() {
        return true;
    }

    false
}

// 认证请求的辅助函数
pub async fn authenticate_request(
    state: &AppState,
    headers: &HeaderMap,
    jar: &CookieJar,
) -> Result<crate::config::AppConfig, String> {
    // 首先检查Authorization头
    if let Some(auth_header) = headers.get(AUTHORIZATION) {
        if let Ok(auth_str) = auth_header.to_str() {
            // 检查JWT认证方式
            if let Some(jwt_token) = auth_str.strip_prefix("Bearer ") {
                // 尝试解析JWT令牌以获取应用ID
                let app_id = try_extract_app_id_from_jwt_token(jwt_token);
                
                // 检查应用是否禁用认证
                if let Some(id) = app_id {
                    if let Some(app) = find_app_by_id(state, &id) {
                        if !app.auth_enabled {
                            return Err("应用认证被禁用".to_string());
                        }
                    }
                }
                
                // 先尝试JWT认证
                match authenticate_jwt(state, jwt_token).await {
                    Ok(app_config) => return Ok(app_config),
                    Err(jwt_err) => {
                        // 检查是否是由于应用认证被禁用导致的错误
                        if jwt_err.contains("应用认证被禁用") {
                            return Err(jwt_err); // 直接返回，让中间件处理
                        }
                        
                        // 尝试将Bearer令牌作为API密钥处理，先检查是否为禁用认证的应用的API密钥
                        if let Some(app) = find_app_by_api_key(state, jwt_token) {
                            if !app.auth_enabled {
                                return Err("应用认证被禁用".to_string());
                            }
                        }
                        
                        // 如果JWT认证失败，尝试将Bearer令牌作为API密钥处理
                        match authenticate_api_key(state, jwt_token).await {
                            Ok(app_config) => return Ok(app_config),
                            Err(api_key_err) => {
                                // 检查是否是由于应用认证被禁用导致的错误
                                if api_key_err.contains("应用认证被禁用") {
                                    return Err(api_key_err); // 直接返回，让中间件处理
                                } else {
                                    // 对于其他API密钥错误，返回API密钥错误而不是JWT错误
                                    // 这样可以确保如果API密钥对应的应用禁用了认证，会返回正确的错误信息
                                    return Err(api_key_err);
                                }
                            }
                        }
                    }
                }
            } 
            // 检查API密钥认证方式
            else if let Some(api_key) = auth_str.strip_prefix("ApiKey ") {
                // 检查是否为禁用认证的应用的API密钥
                if let Some(app) = find_app_by_api_key(state, api_key) {
                    if !app.auth_enabled {
                        return Err("应用认证被禁用".to_string());
                    }
                }
                
                return authenticate_api_key(state, api_key).await;
            }
        }
    }

    // 检查X-API-Key头
    if let Some(api_key_header) = headers.get("X-API-Key") {
        if let Ok(api_key) = api_key_header.to_str() {
            // 检查是否为禁用认证的应用的API密钥
            if let Some(app) = find_app_by_api_key(state, api_key) {
                if !app.auth_enabled {
                    return Err("应用认证被禁用".to_string());
                }
            }
            
            return authenticate_api_key(state, api_key).await;
        }
    }

    // 检查Cookie中的API密钥
    if let Some(cookie) = jar.get("api_key") {
        let api_key = cookie.value();
        // 检查是否为禁用认证的应用的API密钥
        if let Some(app) = find_app_by_api_key(state, api_key) {
            if !app.auth_enabled {
                return Err("应用认证被禁用".to_string());
            }
        }
        
        return authenticate_api_key(state, api_key).await;
    }

    Err("认证失败：未提供有效的认证信息".to_string())
}

// 尝试从JWT令牌中提取应用ID（不验证签名）
fn try_extract_app_id_from_jwt_token(token: &str) -> Option<String> {
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use base64::Engine;

    // 分割JWT令牌
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    
    // 解码payload部分（第二部分）
    let payload_b64 = parts[1];
    let payload_json = match URL_SAFE_NO_PAD.decode(payload_b64) {
        Ok(decoded) => String::from_utf8(decoded).ok()?,
        Err(_) => return None,
    };
    
    // 解析JSON并提取app_id
    let payload: serde_json::Value = match serde_json::from_str(&payload_json) {
        Ok(v) => v,
        Err(_) => return None,
    };
    
    // 尝试获取app_id字段
    payload.get("app_id").and_then(|v| v.as_str()).map(|s| s.to_string())
}

// 根据API密钥查找应用
fn find_app_by_api_key(state: &AppState, api_key: &str) -> Option<crate::config::AppConfig> {
    state.storage_manager.config.auth.apps
        .iter()
        .find(|app| app.api_key == api_key)
        .cloned()
}

// 根据应用ID查找应用
fn find_app_by_id(state: &AppState, app_id: &str) -> Option<crate::config::AppConfig> {
    state.storage_manager.config.auth.apps
        .iter()
        .find(|app| app.id == app_id)
        .cloned()
}

// JWT认证
pub async fn authenticate_jwt(state: &AppState, token: &str) -> Result<crate::config::AppConfig, String> {
    let secret = &state.storage_manager.config.auth.jwt_secret;
    
    // 解码JWT
    let token_data = decode::<JwtClaims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::new(Algorithm::HS256),
    );

    match token_data {
        Ok(token_data) => {
            let app_id = token_data.claims.app_id.clone();
            
            // 首先查找对应的应用配置，不考虑auth_enabled状态
            let app_found = state.storage_manager.config.auth.apps.iter()
                .find(|app| app.id == app_id);
            
            match app_found {
                Some(app) => {
                    // 检查应用认证是否启用
                    if !app.auth_enabled {
                        return Err("应用认证被禁用".to_string());
                    }
                    
                    // 检查是否支持JWT认证方式
                    if app.auth_methods.is_empty() || app.auth_methods.contains(&AuthMethod::Jwt) {
                        Ok(app.clone())
                    } else {
                        // 应用存在但不支持JWT认证方式
                        Err("应用不支持JWT认证方式".to_string())
                    }
                }
                None => {
                    // 应用不存在
                    Err("认证失败：无效的应用ID".to_string())
                }
            }
        }
        Err(_) => Err("认证失败：无效的JWT令牌".to_string()),
    }
}

// API密钥认证
pub async fn authenticate_api_key(state: &AppState, api_key: &str) -> Result<crate::config::AppConfig, String> {
    // 首先查找应用，不考虑auth_enabled状态
    let app_found = state.storage_manager.config.auth.apps.iter()
        .find(|app| app.api_key == api_key);
    
    match app_found {
        Some(app) => {
            // 检查应用认证是否启用
            if !app.auth_enabled {
                return Err("应用认证被禁用".to_string());
            }
            
            // 检查是否支持API密钥认证方式
            if app.auth_methods.is_empty() || app.auth_methods.contains(&AuthMethod::ApiKey) {
                Ok(app.clone())
            } else {
                Err("认证失败：无效的API密钥".to_string())
            }
        }
        None => Err("认证失败：无效的API密钥".to_string()),
    }
}



// 速率限制器
#[derive(Debug, Clone)]
pub struct RateLimiter {
    limits: Arc<RwLock<HashMap<String, Vec<tokio::time::Instant>>>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            limits: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn check_rate_limit(&self, app_id: &str, max_requests: u32) -> Result<(), ()> {
        let now = tokio::time::Instant::now();
        let hour_ago = now - tokio::time::Duration::from_secs(3600); // 1小时前

        // 使用写锁来确保操作的原子性，避免竞态条件
        let mut limits = self.limits.write().await;

        // 获取该应用的请求时间列表
        let app_requests = limits.entry(app_id.to_string()).or_insert_with(Vec::new);

        // 移除一小时前的请求记录
        app_requests.retain(|&time| time > hour_ago);

        // 检查是否超过限制
        if app_requests.len() >= max_requests as usize {
            return Err(());
        }

        // 添加当前请求时间
        app_requests.push(now);

        Ok(())
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

// 辅助函数：从请求路径中提取应用ID
fn extract_app_id_from_request(req: &Request<Body>) -> String {
    let uri = req.uri().path();
    let parts: Vec<&str> = uri.split('/').collect();
    
    // 上传接口: /upload/{app_id}/{id} 或 /upload/{id}
    // 获取接口: /image/{app_id}/{id} 或 /image/{id}
    if parts.len() >= 3 {
        if (parts[1] == "upload" || parts[1] == "image") && parts.len() >= 4 {
            // 有应用ID的情况: /upload/{app_id}/{id} 或 /image/{app_id}/{id}
            parts[2].to_string()
        } else {
            // 没有应用ID的情况，使用默认应用ID
            "default".to_string()
        }
    } else {
        "default".to_string()
    }
}

// 辅助函数：创建默认认证应用
fn create_default_auth_app(state: &AppState, app_id: &str) -> AuthenticatedApp {
    // 查找应用配置，如果找不到则使用默认值
    if let Some(app_config) = state.storage_manager.config.auth.apps.iter().find(|app| app.id == app_id) {
        AuthenticatedApp {
            id: app_config.id.clone(),
            name: app_config.name.clone(),
            permission: AuthPermission {
                read: app_config.read_permission,
                write: app_config.write_permission,
            },
        }
    } else {
        // 如果找不到应用，使用默认配置
        AuthenticatedApp {
            id: app_id.to_string(),
            name: app_id.to_string(),
            permission: AuthPermission {
                read: true,
                write: true,
            },
        }
    }
}

// 辅助函数：从请求头中提取令牌
fn extract_token_from_headers(headers: &HeaderMap) -> Option<String> {
    if let Some(auth_header) = headers.get(AUTHORIZATION) {
        if let Ok(auth_str) = auth_header.to_str() {
            if let Some(token) = auth_str.strip_prefix("Bearer ").or_else(|| auth_str.strip_prefix("ApiKey ")) {
                return Some(token.to_string());
            }
        }
    }
    None
}