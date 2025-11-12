#!/bin/bash

echo "=== 认证功能测试脚本 ==="
echo ""

# 启动服务器
echo "启动服务器..."
cd /home/zyx/devops/rustProjects/image-cache-server
./target/debug/image-cache-server --config config.toml &
SERVER_PID=$!
echo "服务器PID: $SERVER_PID"

# 等待服务器启动
sleep 5

# 测试1: dms应用 - auth_enabled=false，应该跳过认证
echo ""
echo "=== 测试1: dms应用 (auth_enabled=false) ==="
echo "请求: GET / -H 'Authorization: Bearer dms123456'"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" -H "Authorization: Bearer dms123456" http://localhost:3001/)
echo "$RESPONSE"

# 测试2: dms应用 - 不带认证信息，也应该跳过认证
echo ""
echo "=== 测试2: dms应用 (无认证信息) ==="
echo "请求: GET /"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" http://localhost:3001/)
echo "$RESPONSE"

# 测试3: default应用 - auth_enabled=true，需要认证
echo ""
echo "=== 测试3: default应用 (auth_enabled=true) ==="
echo "请求: GET / -H 'Authorization: Bearer default123456'"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" -H "Authorization: Bearer default123456" http://localhost:3001/)
echo "$RESPONSE"

# 测试4: 错误的API密钥
echo ""
echo "=== 测试4: 错误的API密钥 ==="
echo "请求: GET / -H 'Authorization: Bearer wrong-key'"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" -H "Authorization: Bearer wrong-key" http://localhost:3001/)
echo "$RESPONSE"

# 测试5: 使用正确的API密钥但格式错误
echo ""
echo "=== 测试5: 使用ApiKey前缀 ==="
echo "请求: GET / -H 'Authorization: ApiKey dms123456'"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" -H "Authorization: ApiKey dms123456" http://localhost:3001/)
echo "$RESPONSE"

# 测试6: 使用X-API-Key头
echo ""
echo "=== 测试6: 使用X-API-Key头 ==="
echo "请求: GET / -H 'X-API-Key: dms123456'"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" -H "X-API-Key: dms123456" http://localhost:3001/)
echo "$RESPONSE"

# 清理
echo ""
echo "停止服务器..."
kill $SERVER_PID 2>/dev/null

echo ""
echo "=== 测试完成 ==="