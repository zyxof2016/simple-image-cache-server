use simple_image_cache_server::cache::{CachedImage, MemoryCache};
use bytes::Bytes;
use tokio::time::Instant;

#[tokio::test]
async fn test_memory_eviction() {
    // 创建一个只有100字节的内存缓存
    let cache = MemoryCache::new_with_max_memory(100);
    
    // 创建一些测试数据
    let small_data = Bytes::from("small_data"); // 10字节
    let large_data = Bytes::from(vec![0u8; 150]); // 150字节，超过内存限制
    
    println!("Small data size: {}", small_data.len());
    println!("Large data size: {}", large_data.len());
    println!("Cache max memory: {}", cache.get_max_memory());
    
    let small_image = CachedImage {
        data: small_data.clone(),
        created_at: Instant::now(),
        ttl: 3600,
    };
    
    let large_image = CachedImage {
        data: large_data.clone(),
        created_at: Instant::now(),
        ttl: 3600,
    };
    
    // 插入小数据应该成功
    let result = cache.insert("small".to_string(), small_image);
    println!("Insert small result: {:?}", result);
    assert!(result.is_ok());
    
    // 检查小数据是否插入成功
    let retrieved = cache.get("small");
    assert!(retrieved.is_some());
    assert_eq!(retrieved.unwrap().data, small_data);
    
    // 插入大数据应该失败（因为会超出内存限制）
    let result = cache.insert("large".to_string(), large_image.clone());
    println!("Insert large result: {:?}", result);
    assert!(result.is_err());
    
    // 检查大数据是否没有插入
    let retrieved = cache.get("large");
    assert!(retrieved.is_none());
    
    // 测试带淘汰机制的插入
    let result = cache.insert_with_eviction("large".to_string(), large_image);
    // 在这种情况下，由于大数据本身超过了内存限制，所以应该失败
    println!("Insert with eviction result: {:?}", result);
    assert!(result.is_err());
}

#[tokio::test]
async fn test_memory_eviction_with_sufficient_space_after_eviction() {
    // 创建一个有足够空间的内存缓存
    let cache = MemoryCache::new_with_max_memory(100); // 100字节限制
    
    // 创建一些测试数据
    let data1 = Bytes::from(vec![0u8; 30]); // 30字节
    let data2 = Bytes::from(vec![0u8; 30]); // 30字节
    let data3 = Bytes::from(vec![0u8; 50]); // 50字节，总共80字节，超过了100字节限制
    
    println!("Data1 size: {}", data1.len());
    println!("Data2 size: {}", data2.len());
    println!("Data3 size: {}", data3.len());
    println!("Cache max memory: {}", cache.get_max_memory());
    
    // 插入数据
    let image1 = CachedImage {
        data: data1.clone(),
        created_at: Instant::now(),
        ttl: 3600,
    };
    let result = cache.insert("key1".to_string(), image1);
    println!("Insert key1 result: {:?}", result);
    assert!(result.is_ok());
    
    let image2 = CachedImage {
        data: data2.clone(),
        created_at: Instant::now(),
        ttl: 3600,
    };
    let result = cache.insert("key2".to_string(), image2);
    println!("Insert key2 result: {:?}", result);
    assert!(result.is_ok());
    
    // 当前内存使用: 30 + 30 = 60字节
    println!("Current memory usage: {}", cache.get_memory_usage());
    
    let image3 = CachedImage {
        data: data3.clone(),
        created_at: Instant::now(),
        ttl: 3600,
    };
    
    // 插入大数据应该失败（因为会超出内存限制）
    let result = cache.insert("key3".to_string(), image3.clone());
    println!("Insert key3 result: {:?}", result);
    assert!(result.is_err());
    
    // 使用淘汰机制插入应该成功（因为会淘汰早期数据来腾出空间）
    let result = cache.insert_with_eviction("key3".to_string(), image3);
    println!("Insert key3 with eviction result: {:?}", result);
    assert!(result.is_ok());
    
    // 检查key3是否插入成功
    let retrieved = cache.get("key3");
    assert!(retrieved.is_some());
    assert_eq!(retrieved.unwrap().data, data3);
    
    // 检查最早插入的key1是否已经被淘汰（因为key2+key3 = 30+50=80 > 100，只有淘汰key1才能腾出足够空间）
    let retrieved = cache.get("key1");
    assert!(retrieved.is_none());
}