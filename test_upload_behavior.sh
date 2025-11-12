#!/bin/bash

echo "=== 上传功能测试脚本 ==="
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
echo "创建测试图片..."
echo "test image data" > /tmp/test_image.jpg

# 测试1: dms应用上传 - auth_enabled=false，应该成功
echo ""
echo "=== 测试1: dms应用上传 (auth_enabled=false) ==="
echo "请求: POST /upload/dms/459"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" \
    -F "image=@/tmp/test_image.jpg" \
    -H "Authorization: Bearer dms123456" \
    http://localhost:3001/upload/dms/459)
echo "$RESPONSE"

# 测试2: dms应用上传 - 不带认证信息，应该成功
echo ""
echo "=== 测试2: dms应用上传 (无认证信息) ==="
echo "请求: POST /upload/dms/460"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" \
    -F "image=@/tmp/test_image.jpg" \
    http://localhost:3001/upload/dms/460)
echo "$RESPONSE"

# 测试3: default应用上传 - auth_enabled=true，需要认证
echo ""
echo "=== 测试3: default应用上传 (auth_enabled=true) ==="
echo "请求: POST /upload/default/461"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" \
    -F "image=@/tmp/test_image.jpg" \
    -H "Authorization: Bearer default123456" \
    http://localhost:3001/upload/default/461)
echo "$RESPONSE"

# 测试4: 获取dms应用的图片
echo ""
echo "=== 测试4: 获取dms应用的图片 ==="
echo "请求: GET /image/dms/459"
RESPONSE=$(curl -s -w "\n状态码: %{http_code}\n" \
    -H "Authorization: Bearer dms123456" \
    http://localhost:3001/image/dms/459)
echo "$RESPONSE"

# 清理
echo ""
echo "停止服务器..."
kill $SERVER_PID 2>/dev/null
rm -f /tmp/test_image.jpg

echo ""
echo "=== 测试完成 ==="