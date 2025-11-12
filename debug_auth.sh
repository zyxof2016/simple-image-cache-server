#!/bin/bash

echo "=== 认证问题调试 ==="
echo ""

# 检查配置文件
echo "检查配置文件中的dms应用配置："
grep -A 10 "id = \"dms\"" /home/zyx/devops/rustProjects/image-cache-server/config.toml

echo ""
echo "检查环境变量中的API_KEY_DMS："
grep "API_KEY_DMS" /home/zyx/devops/rustProjects/image-cache-server/.env

echo ""
echo "启动服务器..."
cd /home/zyx/devops/rustProjects/image-cache-server
./target/debug/image-cache-server --config config.toml &
SERVER_PID=$!

echo "服务器PID: $SERVER_PID"

# 等待服务器启动
sleep 5

# 测试根路径
echo ""
echo "测试1: 根路径（应该成功）"
curl -s -w "\n状态码: %{http_code}\n" http://localhost:3001/

# 测试dms应用
echo ""
echo "测试2: dms应用上传"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" -F "image=@/tmp/test_image.jpg" -H "Authorization: Bearer dms123456" http://localhost:3001/upload/dms/459)
echo "$RESPONSE"

# 获取响应内容
echo ""
echo "获取详细响应："
curl -s -F "image=@/tmp/test_image.jpg" -H "Authorization: Bearer dms123456" http://localhost:3001/upload/dms/459

# 停止服务器
echo ""
echo "停止服务器..."
kill $SERVER_PID 2>/dev/null

# 清理
rm -f /tmp/test_image.jpg

echo ""
echo "=== 调试完成 ==="