#!/bin/bash

# Redis集群验证脚本
# 验证Redis集群和图片缓存服务器配置

echo "验证Redis集群配置..."

# 检查Redis集群状态
echo "1. 检查集群状态..."
CLUSTER_STATE=$(redis-cli -p 7000 -a myRedisPassword123 cluster info | grep cluster_state | cut -d: -f2 | tr -d '\r\n')
if [ "$CLUSTER_STATE" = "ok" ]; then
    echo "✓ 集群状态正常: $CLUSTER_STATE"
else
    echo "✗ 集群状态异常: $CLUSTER_STATE"
    exit 1
fi

# 检查节点数量
echo "2. 检查节点数量..."
NODE_COUNT=$(redis-cli -p 7000 -a myRedisPassword123 cluster nodes | wc -l)
if [ "$NODE_COUNT" -ge 6 ]; then
    echo "✓ 节点数量正常: $NODE_COUNT 个节点"
else
    echo "✗ 节点数量异常: $NODE_COUNT 个节点"
    exit 1
fi

# 测试数据读写
echo "3. 测试数据读写..."
redis-cli -c -p 7000 -a myRedisPassword123 set test_cache_key "Test Image Data" >/dev/null 2>&1
TEST_VALUE=$(redis-cli -c -p 7000 -a myRedisPassword123 get test_cache_key | tr -d '\r\n')
if [ "$TEST_VALUE" = "Test Image Data" ]; then
    echo "✓ 数据读写正常"
    # 清理测试数据
    redis-cli -c -p 7000 -a myRedisPassword123 del test_cache_key >/dev/null 2>&1
else
    echo "✗ 数据读写异常"
    exit 1
fi

# 检查图片缓存服务器配置
echo "4. 检查图片缓存服务器配置..."
if [ -f "config.toml" ]; then
    DEPLOYMENT_MODE=$(grep -A 10 "\[deployment\]" config.toml | grep "mode" | cut -d'=' -f2 | tr -d ' "' | tr -d '\r\n')
    STORAGE_MODE=$(grep -A 10 "\[deployment\]" config.toml | grep "storage_mode" | cut -d'=' -f2 | tr -d ' "' | tr -d '\r\n')
    REDIS_ENABLED=$(grep -A 5 "\[redis\]" config.toml | grep "enabled" | cut -d'=' -f2 | tr -d ' ' | tr -d '\r\n')
    
    echo "   部署模式: $DEPLOYMENT_MODE"
    echo "   存储模式: $STORAGE_MODE"
    echo "   Redis启用: $REDIS_ENABLED"
    
    if [ "$DEPLOYMENT_MODE" = "cluster" ] && [ "$STORAGE_MODE" = "redis" ] && [ "$REDIS_ENABLED" = "true" ]; then
        echo "✓ 图片缓存服务器配置正确"
    else
        echo "⚠ 图片缓存服务器配置可能需要调整"
        echo "  建议配置:"
        echo "  [deployment]"
        echo "  mode = \"cluster\""
        echo "  storage_mode = \"redis\""
        echo "  [redis]"
        echo "  enabled = true"
    fi
else
    echo "✗ config.toml 文件不存在"
fi

# 检查集群节点配置
echo "5. 检查集群节点配置..."
CLUSTER_NODES=$(grep -A 10 "cluster_nodes" config.toml | grep "redis://" | wc -l)
if [ "$CLUSTER_NODES" -ge 3 ]; then
    echo "✓ 集群节点配置正常: $CLUSTER_NODES 个节点"
else
    echo "⚠ 集群节点配置可能需要调整"
fi

echo ""
echo "Redis集群配置验证完成！"
echo ""
echo "集群信息:"
echo "- 集群状态: $CLUSTER_STATE"
echo "- 节点数量: $NODE_COUNT 个节点"
echo "- 端口范围: 7000-7005"
echo "- 密码: myRedisPassword123"
echo ""
echo "图片缓存服务器现在可以连接到Redis集群"
echo "要启动服务器，请使用: cargo run"
echo ""
echo "要停止Redis集群，运行: pkill -f 'redis-server.*700[0-5]'"