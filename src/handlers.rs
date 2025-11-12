use crate::{storage::StorageManager, auth::{AuthExtractor, RateLimiter}};
use axum::{
    extract::{Multipart, Path, State},
    http::{StatusCode, header},
    response::{Json, IntoResponse},
};
use serde::Serialize;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub storage_manager: Arc<StorageManager>,
    pub rate_limiter: Arc<RateLimiter>,
}

#[derive(Serialize)]
pub struct UploadResponse {
    pub id: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

pub async fn root() -> &'static str {
    "分布式图片缓存服务器正在运行中..."
}

// 新的上传接口，包含应用标识和认证检查
pub async fn upload_image_with_app_id(
    auth: AuthExtractor,
    State(state): State<AppState>,
    Path((app_id, id)): Path<(String, String)>,
    mut multipart: Multipart,
) -> Result<Json<UploadResponse>, (StatusCode, Json<ErrorResponse>)> {
    // 检查应用是否禁用了认证
    let app_config = state.storage_manager.config.auth.apps
        .iter()
        .find(|app| app.id == app_id);
    
    if let Some(app) = app_config {
        if app.auth_enabled {
            // 应用启用了认证，需要验证
            // 验证应用标识是否匹配认证的应用
            if auth.0.id != app_id {
                return Err((StatusCode::FORBIDDEN, Json(ErrorResponse { 
                    error: "应用标识不匹配".to_string() 
                })));
            }

            // 检查写权限
            if !auth.0.permission.write {
                return Err((StatusCode::FORBIDDEN, Json(ErrorResponse { 
                    error: "无写权限".to_string() 
                })));
            }
        }
        // 如果应用禁用了认证，auth.0 可能不是正确的认证应用，但我们会继续执行
        // 因为认证中间件应该跳过认证，但AuthExtractor仍然会被创建（使用默认值）
    } else {
        // 应用不存在
        return Err((StatusCode::FORBIDDEN, Json(ErrorResponse { 
            error: "应用不存在".to_string() 
        })));
    }

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("file");
        if name == "image" || name == "file" {
            let file_data = field
                .bytes()
                .await
                .map_err(|_| (StatusCode::BAD_REQUEST, Json(ErrorResponse { error: "无法读取文件数据".to_string() })))?;
                
            // 检查文件大小
            if file_data.len() > state.storage_manager.config.cache.max_image_size {
                let max_size_str = format_size(state.storage_manager.config.cache.max_image_size);
                let file_size_str = format_size(file_data.len());
                return Err((StatusCode::PAYLOAD_TOO_LARGE, Json(ErrorResponse { 
                    error: format!("文件大小超过限制: 当前文件大小 {}, 服务最大限制 {}", file_size_str, max_size_str) 
                })));
            }
            
            // 存储图片（路径中的应用ID只用于认证和速率控制，存储时只使用图片ID）
            if let Err(e) = state.storage_manager.store_image(id.clone(), file_data).await {
                eprintln!("存储图片失败: {}", e); // 记录详细错误到日志（仅在服务器端）
                return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: "服务器内部错误".to_string() })));
            }
            
            return Ok(Json(UploadResponse {
                id,
                message: "图片上传成功".to_string(),
            }));
        }
    }
    
    Err((StatusCode::BAD_REQUEST, Json(ErrorResponse { error: "未找到图片文件".to_string() })))
}

// 不带应用标识的上传接口（使用认证的应用标识）
pub async fn upload_image_with_id(
    auth: AuthExtractor,
    State(state): State<AppState>,
    Path(id): Path<String>,
    mut multipart: Multipart,
) -> Result<Json<UploadResponse>, (StatusCode, Json<ErrorResponse>)> {
    // 检查写权限
    if !auth.0.permission.write {
        return Err((StatusCode::FORBIDDEN, Json(ErrorResponse { 
            error: "无写权限".to_string() 
        })));
    }

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("file");
        if name == "image" || name == "file" {
            let file_data = field
                .bytes()
                .await
                .map_err(|_| (StatusCode::BAD_REQUEST, Json(ErrorResponse { error: "无法读取文件数据".to_string() })))?;
                
            // 检查文件大小
            if file_data.len() > state.storage_manager.config.cache.max_image_size {
                let max_size_str = format_size(state.storage_manager.config.cache.max_image_size);
                let file_size_str = format_size(file_data.len());
                return Err((StatusCode::PAYLOAD_TOO_LARGE, Json(ErrorResponse { 
                    error: format!("文件大小超过限制: 当前文件大小 {}, 服务最大限制 {}", file_size_str, max_size_str) 
                })));
            }
            
            // 存储图片（简化功能：不区分应用，直接使用ID作为存储键）
            if let Err(e) = state.storage_manager.store_image(id.clone(), file_data).await {
                eprintln!("存储图片失败: {}", e); // 记录详细错误到日志（仅在服务器端）
                return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: "服务器内部错误".to_string() })));
            }
            
            return Ok(Json(UploadResponse {
                id,
                message: "图片上传成功".to_string(),
            }));
        }
    }
    
    Err((StatusCode::BAD_REQUEST, Json(ErrorResponse { error: "未找到图片文件".to_string() })))
}

// 自动生成ID的上传接口
pub async fn upload_image(
    auth: AuthExtractor,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<UploadResponse>, (StatusCode, Json<ErrorResponse>)> {
    // 检查写权限
    if !auth.0.permission.write {
        return Err((StatusCode::FORBIDDEN, Json(ErrorResponse { 
            error: "无写权限".to_string() 
        })));
    }

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("file");
        if name == "image" || name == "file" {
            let file_data = field
                .bytes()
                .await
                .map_err(|_| (StatusCode::BAD_REQUEST, Json(ErrorResponse { error: "无法读取文件数据".to_string() })))?;
                
            // 检查文件大小
            if file_data.len() > state.storage_manager.config.cache.max_image_size {
                let max_size_str = format_size(state.storage_manager.config.cache.max_image_size);
                let file_size_str = format_size(file_data.len());
                return Err((StatusCode::PAYLOAD_TOO_LARGE, Json(ErrorResponse { 
                    error: format!("文件大小超过限制: 当前文件大小 {}, 服务最大限制 {}", file_size_str, max_size_str) 
                })));
            }
            
            // 生成唯一ID
            let id = Uuid::new_v4().to_string();
            
            // 存储图片（简化功能：不区分应用，直接使用ID作为存储键）
            if let Err(e) = state.storage_manager.store_image(id.clone(), file_data).await {
                eprintln!("存储图片失败: {}", e); // 记录详细错误到日志（仅在服务器端）
                return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: "服务器内部错误".to_string() })));
            }
            
            return Ok(Json(UploadResponse {
                id,
                message: "图片上传成功".to_string(),
            }));
        }
    }
    
    Err((StatusCode::BAD_REQUEST, Json(ErrorResponse { error: "未找到图片文件".to_string() })))
}

// 新的获取图片接口，包含应用标识和认证检查
pub async fn get_image_with_app_id(
    auth: AuthExtractor,
    State(state): State<AppState>,
    Path((app_id, id)): Path<(String, String)>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    // 检查应用是否禁用了认证
    let app_config = state.storage_manager.config.auth.apps
        .iter()
        .find(|app| app.id == app_id);
    
    if let Some(app) = app_config {
        if app.auth_enabled {
            // 应用启用了认证，需要验证
            // 验证应用标识是否匹配认证的应用
            if auth.0.id != app_id {
                return Err((StatusCode::FORBIDDEN, Json(ErrorResponse { 
                    error: "应用标识不匹配".to_string() 
                })));
            }

            // 检查读权限
            if !auth.0.permission.read {
                return Err((StatusCode::FORBIDDEN, Json(ErrorResponse { 
                    error: "无读权限".to_string() 
                })));
            }
        }
        // 如果应用禁用了认证，继续执行获取图片逻辑
    } else {
        // 应用不存在
        return Err((StatusCode::FORBIDDEN, Json(ErrorResponse { 
            error: "应用不存在".to_string() 
        })));
    }

    // 获取图片（路径中的应用ID只用于认证和速率控制，获取时只使用图片ID）
    match state.storage_manager.get_image(&id).await {
        Ok(Some(data)) => {
            // 检查图片是否是某种格式（简单方法：检查文件头）
            let content_type = detect_content_type(&data);
            
            // 创建响应
            let mut headers = axum::http::HeaderMap::new();
            headers.insert(
                header::CONTENT_TYPE,
                content_type.parse().unwrap_or_else(|_| "application/octet-stream".parse().unwrap())
            );
            headers.insert(
                header::CONTENT_LENGTH,
                data.len().to_string().parse().unwrap()
            );
            
            Ok((headers, data))
        },
        Ok(None) => Err((StatusCode::NOT_FOUND, Json(ErrorResponse { error: "图片不存在或已过期".to_string() }))),
        Err(e) => {
            eprintln!("获取图片失败: {}", e); // 记录详细错误到日志
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: "服务器内部错误".to_string() })))
        },
    }
}

// 不带应用标识的获取图片接口（使用认证的应用标识）
pub async fn get_image(
    auth: AuthExtractor,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    // 检查读权限
    if !auth.0.permission.read {
        return Err((StatusCode::FORBIDDEN, Json(ErrorResponse { 
            error: "无读权限".to_string() 
        })));
    }

    // 获取图片（简化功能：不区分应用，直接使用ID作为存储键）
    match state.storage_manager.get_image(&id).await {
        Ok(Some(data)) => {
            // 检查图片是否是某种格式（简单方法：检查文件头）
            let content_type = detect_content_type(&data);
            
            // 创建响应
            let mut headers = axum::http::HeaderMap::new();
            headers.insert(
                header::CONTENT_TYPE,
                content_type.parse().unwrap_or_else(|_| "application/octet-stream".parse().unwrap())
            );
            headers.insert(
                header::CONTENT_LENGTH,
                data.len().to_string().parse().unwrap()
            );
            
            Ok((headers, data))
        },
        Ok(None) => Err((StatusCode::NOT_FOUND, Json(ErrorResponse { error: "图片不存在或已过期".to_string() }))),
        Err(e) => {
            eprintln!("获取图片失败: {}", e); // 记录详细错误到日志
            Err((StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: "服务器内部错误".to_string() })))
        },
    }
}

// 检测图片类型的函数，增强安全性
fn detect_content_type(data: &[u8]) -> String {
    if data.len() < 2 {
        return "application/octet-stream".to_string();
    }
    
    // 检查文件头以确定类型
    match (data[0], data[1]) {
        (0xFF, 0xD8) => "image/jpeg".to_string(), // JPEG
        _ => {
            if data.len() < 4 {
                return "application/octet-stream".to_string();
            }
            
            match &data[0..4] {
                [0x89, 0x50, 0x4E, 0x47] => "image/png".to_string(), // PNG
                [0x47, 0x49, 0x46, _] => "image/gif".to_string(),    // GIF
                [0x42, 0x4D, _, _] => "image/bmp".to_string(),       // BMP
                [0x52, 0x49, 0x46, 0x46] => "image/webp".to_string(), // WebP (actually RIFF format)
                _ => {
                    // 额外检查：验证是否为有效的图片格式
                    // 对于JPEG，检查是否有正确的SOI标记
                    if data[0] == 0xFF && data[1] == 0xD8 {
                        // JPEG需要在文件头附近有标记
                        for i in 2..std::cmp::min(10, data.len()) {
                            if data[i] == 0xFF {
                                if i + 1 < data.len() && data[i + 1] != 0x00 && data[i + 1] != 0xFF {
                                    return "image/jpeg".to_string();
                                }
                            }
                        }
                    }
                    "application/octet-stream".to_string() // Default to octet-stream if unknown
                }
            }
        }
    }
}

// 格式化大小的函数，自动选择合适的单位
fn format_size(size: usize) -> String {
    const KB: usize = 1024;
    const MB: usize = 1024 * 1024;
    const GB: usize = 1024 * 1024 * 1024;

    if size >= GB {
        format!("{:.2} GB", size as f64 / GB as f64)
    } else if size >= MB {
        format!("{:.2} MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:.2} KB", size as f64 / KB as f64)
    } else {
        format!("{} B", size)
    }
}