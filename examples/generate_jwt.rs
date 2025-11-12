use simple_image_cache_server::jwt_utils::generate_jwt_token;
use simple_image_cache_server::config::Config;

fn main() {
    let config = Config::from_file().expect("Failed to load config");
    
    // 生成JWT令牌
    match generate_jwt_token("default", &config) {
        Ok(token) => {
            println!("JWT Token generated successfully:");
            println!("{}", token);
            
            // 使用示例
            println!("\n使用示例:");
            println!("curl -H \"Authorization: Bearer {}\" http://localhost:3001/image", token);
        }
        Err(e) => {
            eprintln!("Failed to generate JWT token: {}", e);
        }
    }
}