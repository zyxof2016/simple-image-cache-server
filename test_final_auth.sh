#!/bin/bash

echo "=== 最终认证功能测试 ==="
echo ""

# 启动服务器
echo "启动服务器..."
cd /home/zyx/devops/rustProjects/image-cache-server
./target/debug/image-cache-server --config config.toml &
SERVER_PID=$!
echo "服务器PID: $SERVER_PID"

# 等待服务器启动
sleep 5

# 创建测试图片文件
echo "test image data for testing" > /tmp/test_image.jpg

# 测试1: dms应用上传 - auth_enabled=false，应该成功
echo ""
echo "=== 测试1: dms应用上传 (auth_enabled=false) ==="
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" \
    -F "image=@/tmp/test_image.jpg" \
    -H "Authorization: Bearer dms123456" \
    http://localhost:3001/upload/dms/459)
echo "$RESPONSE"

# 测试2: dms应用获取图片
echo ""
echo "=== 测试2: dms应用获取图片 ==="
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" \
    -H "Authorization: Bearer dms123456" \
    http://localhost:3001/image/dms/459)
echo "$RESPONSE"

# 测试3: 不带认证信息的dms应用上传
echo ""
echo "=== 测试3: 不带认证信息的dms应用上传 ==="
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" \
    -F "image=@/tmp/test_image.jpg" \
    http://localhost:3001/upload/dms/460)
echo "$RESPONSE"

# 测试4: default应用上传（需要认证）
echo ""
echo "=== 测试4: default应用上传（需要认证） ==="
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" \
    -F "image=@/tmp/test_image.jpg" \
    -H "Authorization: Bearer default123456" \
    http://localhost:3001/upload/default/461)
echo "$RESPONSE"

# 测试5: 错误的API密钥
echo ""
echo "=== 测试5: 错误的API密钥 ==="
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" \
    -F "image=@/tmp/test_image.jpg" \
    -H "Authorization: Bearer wrong-key" \
    http://localhost:3001/upload/dms/462)
echo "$RESPONSE"

# 清理
echo ""
echo "停止服务器..."
kill $SERVER_PID 2>/dev/null
rm -f /tmp/test_image.jpg

echo ""
echo "=== 测试完成 ==="