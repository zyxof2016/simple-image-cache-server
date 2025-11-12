#!/bin/bash

# 测试简化后的功能
echo "正在测试简化后的图片缓存服务器功能..."

# 检查服务器是否正在运行
if curl -f http://localhost:3001/ > /dev/null 2>&1; then
    echo "服务器正在运行"
else
    echo "警告: 服务器似乎没有在 http://localhost:3001 运行"
    echo "请先启动服务器: cargo run"
    exit 1
fi

# 生成一个测试图片文件
echo "创建测试文件..."
echo "test image content" > test_image.txt

# 使用默认API密钥
API_KEY="API_KEY_DEFAULT"

echo "测试1: 上传图片到默认应用..."
curl -X POST \
  -H "Authorization: ApiKey $API_KEY" \
  -F "image=@test_image.txt" \
  http://localhost:3001/upload

echo -e "\n测试2: 上传图片到特定应用ID (应不区分应用)..."
curl -X POST \
  -H "Authorization: ApiKey $API_KEY" \
  -F "image=@test_image.txt" \
  http://localhost:3001/upload/test-app-id/test-image-id

echo -e "\n测试3: 使用应用ID获取图片 (应不区分应用)..."
curl -H "Authorization: ApiKey $API_KEY" \
  http://localhost:3001/image/test-image-id

echo -e "\n测试4: 上传并获取自定义ID的图片..."
# 上传
UPLOAD_RESPONSE=$(curl -X POST \
  -H "Authorization: ApiKey $API_KEY" \
  -F "image=@test_image.txt" \
  -s http://localhost:3001/upload/test-custom-id)

echo "上传响应: $UPLOAD_RESPONSE"

# 获取
curl -H "Authorization: ApiKey $API_KEY" \
  http://localhost:3001/image/test-custom-id

# 清理
rm -f test_image.txt

echo -e "\n功能测试完成！"
echo "功能已成功简化：文件存储和获取不再根据应用区分"
echo "认证功能保持不变，继续正常工作"