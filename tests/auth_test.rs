use simple_image_cache_server::{
    auth::{RateLimiter, AuthenticatedApp, AuthPermission},
};

#[tokio::test]
async fn test_rate_limiter() {
    let rate_limiter = RateLimiter::new(); // 不再需要传递参数
    
    // 第一次请求应该成功
    assert!(rate_limiter.check_rate_limit("test_app", 2).await.is_ok());
    
    // 第二次请求应该成功
    assert!(rate_limiter.check_rate_limit("test_app", 2).await.is_ok());
    
    // 第三次请求应该失败
    assert!(rate_limiter.check_rate_limit("test_app", 2).await.is_err());
    
    // 不同应用的请求应该成功
    assert!(rate_limiter.check_rate_limit("other_app", 2).await.is_ok());
}

#[tokio::test]
async fn test_rate_limiter_boundary_conditions() {
    let rate_limiter = RateLimiter::new();
    
    // 测试刚好达到限制的边界情况
    assert!(rate_limiter.check_rate_limit("boundary_test", 1).await.is_ok()); // 第1个请求
    assert!(rate_limiter.check_rate_limit("boundary_test", 1).await.is_err()); // 第2个请求，超过限制
    
    // 测试应用ID边界情况
    assert!(rate_limiter.check_rate_limit("", 1).await.is_ok()); // 空ID
    assert!(rate_limiter.check_rate_limit("", 1).await.is_err()); // 再次使用空ID，应该失败
    
    // 测试最大限制值
    assert!(rate_limiter.check_rate_limit("max_limit_test", u32::MAX).await.is_ok());
}

#[tokio::test]
async fn test_rate_limiter_time_expiration() {
    let rate_limiter = RateLimiter::new();
    
    // 使用较小的时间窗口进行测试
    assert!(rate_limiter.check_rate_limit("time_test", 2).await.is_ok());
    assert!(rate_limiter.check_rate_limit("time_test", 2).await.is_ok());
    assert!(rate_limiter.check_rate_limit("time_test", 2).await.is_err()); // 达到限制
    
    // 等待一段时间让请求记录过期（这里我们无法直接测试时间过期，因为时间窗口是1小时）
    // 但我们可以测试在较短时间内的行为
    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    
    // 由于我们的限制是1小时，所以短时间内仍然会失败
    assert!(rate_limiter.check_rate_limit("time_test", 2).await.is_err());
}

#[tokio::test]
async fn test_authenticated_app() {
    let app = AuthenticatedApp {
        id: "test-app".to_string(),
        name: "Test Application".to_string(),
        permission: AuthPermission {
            read: true,
            write: false,
        },
    };
    
    assert_eq!(app.id, "test-app");
    assert_eq!(app.name, "Test Application");
    assert_eq!(app.permission.read, true);
    assert_eq!(app.permission.write, false);
}

#[tokio::test]
async fn test_auth_permission_boundaries() {
    // 测试权限边界情况
    let read_only_app = AuthenticatedApp {
        id: "read_only".to_string(),
        name: "Read Only App".to_string(),
        permission: AuthPermission {
            read: true,
            write: false,
        },
    };
    
    let write_only_app = AuthenticatedApp {
        id: "write_only".to_string(),
        name: "Write Only App".to_string(),
        permission: AuthPermission {
            read: false,
            write: true,
        },
    };
    
    let no_permission_app = AuthenticatedApp {
        id: "no_permission".to_string(),
        name: "No Permission App".to_string(),
        permission: AuthPermission {
            read: false,
            write: false,
        },
    };
    
    let full_permission_app = AuthenticatedApp {
        id: "full_permission".to_string(),
        name: "Full Permission App".to_string(),
        permission: AuthPermission {
            read: true,
            write: true,
        },
    };
    
    // 验证权限设置正确
    assert_eq!(read_only_app.permission.read, true);
    assert_eq!(read_only_app.permission.write, false);
    
    assert_eq!(write_only_app.permission.read, false);
    assert_eq!(write_only_app.permission.write, true);
    
    assert_eq!(no_permission_app.permission.read, false);
    assert_eq!(no_permission_app.permission.write, false);
    
    assert_eq!(full_permission_app.permission.read, true);
    assert_eq!(full_permission_app.permission.write, true);
}