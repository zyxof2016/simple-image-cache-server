use clap::Parser;
use simple_image_cache_server::{
    config::Config,
    jwt_utils::generate_jwt_token,
};

/// JWT令牌生成器
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 应用ID
    #[arg(short, long)]
    app_id: String,

    /// 配置文件路径
    #[arg(short, long, default_value = "config.toml")]
    config: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    
    // 加载配置
    let config = Config::from_file()?;
    
    // 生成JWT令牌
    match generate_jwt_token(&args.app_id, &config) {
        Ok(token) => {
            println!("应用 '{}' 的JWT令牌:", args.app_id);
            println!("{}", token);
            println!();
            println!("使用示例:");
            println!("curl -H \"Authorization: Bearer {}\" http://localhost:3001/image", token);
        }
        Err(e) => {
            eprintln!("为应用 '{}' 生成JWT令牌失败: {}", args.app_id, e);
            std::process::exit(1);
        }
    }
    
    Ok(())
}