use simple_image_cache_server::jwt_utils::generate_jwt_token;
use simple_image_cache_server::config::Config;

fn main() {
    // 从配置文件加载配置
    let config = Config::from_file().expect("Failed to load config");
    
    // 生成不同应用的JWT令牌
    let apps = vec!["default", "dms", "readonly-app", "limited-app"];
    
    for app_id in apps {
        match generate_jwt_token(app_id, &config) {
            Ok(token) => {
                println!("应用 '{}' 的JWT令牌:", app_id);
                println!("{}", token);
                println!("使用示例:");
                println!("curl -H \"Authorization: Bearer {}\" http://localhost:3001/image", token);
                println!();
            }
            Err(e) => {
                eprintln!("为应用 '{}' 生成JWT令牌失败: {}", app_id, e);
            }
        }
    }
}