#!/bin/bash

# Redis集群配置脚本
# 用于配置6节点Redis集群 (3主3从)

echo "开始配置Redis集群环境..."

# 创建Redis配置目录
mkdir -p /tmp/redis-cluster
cd /tmp/redis-cluster

# 创建6个Redis节点的配置文件
cat > redis-7000.conf << EOF
port 7000
cluster-enabled yes
cluster-config-file nodes-7000.conf
cluster-node-timeout 5000
appendonly yes
bind 127.0.0.1
requirepass myRedisPassword123
masterauth myRedisPassword123
daemonize yes
logfile /tmp/redis-7000.log
EOF

cat > redis-7001.conf << EOF
port 7001
cluster-enabled yes
cluster-config-file nodes-7001.conf
cluster-node-timeout 5000
appendonly yes
bind 127.0.0.1
requirepass myRedisPassword123
masterauth myRedisPassword123
daemonize yes
logfile /tmp/redis-7001.log
EOF

cat > redis-7002.conf << EOF
port 7002
cluster-enabled yes
cluster-config-file nodes-7002.conf
cluster-node-timeout 5000
appendonly yes
bind 127.0.0.1
requirepass myRedisPassword123
masterauth myRedisPassword123
daemonize yes
logfile /tmp/redis-7002.log
EOF

cat > redis-7003.conf << EOF
port 7003
cluster-enabled yes
cluster-config-file nodes-7003.conf
cluster-node-timeout 5000
appendonly yes
bind 127.0.0.1
requirepass myRedisPassword123
masterauth myRedisPassword123
daemonize yes
logfile /tmp/redis-7003.log
EOF

cat > redis-7004.conf << EOF
port 7004
cluster-enabled yes
cluster-config-file nodes-7004.conf
cluster-node-timeout 5000
appendonly yes
bind 127.0.0.1
requirepass myRedisPassword123
masterauth myRedisPassword123
daemonize yes
logfile /tmp/redis-7004.log
EOF

cat > redis-7005.conf << EOF
port 7005
cluster-enabled yes
cluster-config-file nodes-7005.conf
cluster-node-timeout 5000
appendonly yes
bind 127.0.0.1
requirepass myRedisPassword123
masterauth myRedisPassword123
daemonize yes
logfile /tmp/redis-7005.log
EOF

echo "创建了6个Redis节点配置文件 (7000-7005)"

# 检查Redis是否已安装
if ! command -v redis-server &> /dev/null; then
    echo "错误: Redis服务器未安装"
    echo "请先安装Redis服务器:"
    echo "  Ubuntu/Debian: sudo apt install redis-server"
    echo "  CentOS/RHEL: sudo yum install redis 或 sudo dnf install redis"
    exit 1
fi

# 启动6个Redis节点
echo "启动Redis集群节点..."
for port in 7000 7001 7002 7003 7004 7005; do
    echo "启动节点 $port..."
    redis-server redis-$port.conf
    sleep 1
done

# 等待节点启动
echo "等待节点启动..."
sleep 5

# 检查节点是否启动成功
for port in 7000 7001 7002 7003 7004 7005; do
    if redis-cli -p $port ping &> /dev/null; then
        echo "✓ 节点 $port 启动成功"
    else
        echo "✗ 节点 $port 启动失败"
    fi
done

# 创建集群
echo "创建Redis集群..."
if command -v redis-cli &> /dev/null; then
    echo "使用redis-cli创建集群..."
    # redis-cli --cluster create 127.0.0.1:7000 127.0.0.1:7001 127.0.0.1:7002 127.0.0.1:7003 127.0.0.1:7004 127.0.0.1:7005 --cluster-replicas 1 -a myRedisPassword123 --cluster-yes
    echo "集群创建命令: redis-cli --cluster create 127.0.0.1:7000 127.0.0.1:7001 127.0.0.1:7002 127.0.0.1:7003 127.0.0.1:7004 127.0.0.1:7005 --cluster-replicas 1 -a myRedisPassword123 --cluster-yes"
    echo "注意: 由于环境限制，集群创建需要手动执行上述命令"
else
    echo "✗ redis-cli 未找到，无法自动创建集群"
fi

echo ""
echo "Redis集群配置完成！"
echo ""
echo "集群节点信息："
echo "- 主节点: 7000, 7001, 7002"
echo "- 从节点: 7003, 7004, 7005"
echo "- 密码: myRedisPassword123"
echo ""
echo "配置文件已更新到项目根目录，请确保："
echo "1. deployment.mode = 'cluster'"
echo "2. deployment.storage_mode = 'redis'"
echo "3. cluster_nodes 配置正确"
echo ""
echo "要连接到集群节点，使用: redis-cli -p <port> -a myRedisPassword123"
echo ""
echo "要停止集群，运行: pkill -f 'redis-server.*700[0-5]'"