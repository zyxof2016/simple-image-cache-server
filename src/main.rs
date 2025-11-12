use axum::{
    extract::{DefaultBodyLimit},
    routing::{get, post},
    Router,
};
use clap::Parser;
use std::sync::Arc;
use tokio::signal;
use simple_image_cache_server::{config::Config, storage::StorageManager, handlers::{AppState, root, upload_image, upload_image_with_id, get_image, upload_image_with_app_id, get_image_with_app_id}, auth::{auth_middleware, RateLimiter}};
use redis::{Client, cluster::ClusterClient};

/// 图片缓存服务器
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 配置文件路径
    #[arg(short, long, default_value = "config.toml")]
    config: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 解析命令行参数
    let args = Args::parse();
    
    // 加载配置
    let config = Config::from_file_path(&args.config)?;
    
    // 初始化 Redis 客户端（如果启用）
    let (redis_client, redis_cluster_client) = if config.redis.enabled {
        match config.deployment.mode {
            simple_image_cache_server::config::DeploymentMode::Cluster => {
                // 集群模式 - 在URL中包含密码
                let cluster_urls: Vec<String> = config.deployment.cluster_nodes
                    .iter()
                    .map(|url| {
                        if url.contains("@") {
                            url.clone()
                        } else if let Some(password) = &config.redis.password {
                            if !password.is_empty() {
                                url.replace("redis://", &format!("redis://:{}@", password))
                            } else {
                                url.clone()
                            }
                        } else {
                            url.clone()
                        }
                    })
                    .collect();
                
                let cluster_client = ClusterClient::new(cluster_urls)?;
                let cluster_conn = Some(cluster_client.get_async_connection().await?);
                (None, cluster_conn)
            },
            simple_image_cache_server::config::DeploymentMode::Standalone => {
                // 单例模式
                let client = Some(Client::open(config.redis.url.as_str())?);
                (client, None)
            }
        }
    } else {
        (None, None)
    };

    // 创建存储管理器
    let storage_manager = Arc::new(StorageManager::new_with_cluster_client(config.clone(), redis_client, redis_cluster_client));

    // 创建速率限制器
    let rate_limiter = Arc::new(RateLimiter::new());

    // 创建应用状态
    let app_state = AppState {
        storage_manager: storage_manager.clone(),
        rate_limiter: rate_limiter.clone(),
    };

    // 创建路由
    let app = Router::new()
        // 根路由
        .route("/", get(root))
        // 上传图片（自动生成ID）
        .route("/upload", post(upload_image))
        // 上传图片（指定ID）
        .route("/upload/:id", post(upload_image_with_id))
        // 上传图片（指定应用ID和图片ID）
        .route("/upload/:app_id/:id", post(upload_image_with_app_id))
        // 获取图片
        .route("/image/:id", get(get_image))
        // 获取图片（指定应用ID和图片ID）
        .route("/image/:app_id/:id", get(get_image_with_app_id))
        // 设置状态
        .with_state(app_state.clone())
        // 添加认证中间件
        .layer(axum::middleware::from_fn_with_state(app_state, auth_middleware))
        // 添加中间件，设置为最大图片大小的2倍，以允许multipart边界和元数据
    .layer(DefaultBodyLimit::max(config.cache.max_image_size * 2));

    // 配置服务器
    let addr = format!("0.0.0.0:{}", config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    
    println!("服务器启动在 http://{}", addr);
    println!("支持的存储模式: {:?}", config.deployment.storage_mode);
    println!("部署模式: {:?}", config.deployment.mode);
    println!("认证状态: {}", if config.auth.enabled { "启用" } else { "禁用" });

    // 启动服务器并添加ConnectInfo扩展
    axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>())
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|e| e.into())
}

// 优雅关闭信号
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("无法监听 Ctrl+C 信号");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("无法监听 SIGTERM 信号")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    println!("接收到关闭信号，正在关闭服务器...");
}