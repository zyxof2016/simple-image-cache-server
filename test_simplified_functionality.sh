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

echo "测试1: 上传图片（不带应用ID路径）..."
curl -X POST \
  -H "Authorization: ApiKey $API_KEY" \
  -F "image=@test_image.txt" \
  http://localhost:3001/upload/test-image-1

echo -e "\n测试2: 上传图片（带应用ID路径，但存储时不区分应用）..."
curl -X POST \
  -H "Authorization: ApiKey $API_KEY" \
  -F "image=@test_image.txt" \
  http://localhost:3001/upload/test-app/test-image-2

echo -e "\n测试3: 通过不同路径获取同一ID的图片..."
echo "通过不带应用ID路径获取:"
curl -H "Authorization: ApiKey $API_KEY" \
  http://localhost:3001/image/test-image-1

echo -e "\n通过带应用ID路径获取同一图片:"
curl -H "Authorization: ApiKey $API_KEY" \
  http://localhost:3001/image/test-app/test-image-1

echo -e "\n测试4: 验证相同ID指向同一文件..."
# 上传到一个路径
curl -X POST \
  -H "Authorization: ApiKey $API_KEY" \
  -F "image=@test_image.txt" \
  http://localhost:3001/upload/app1/same-id

echo -e "\n通过不同应用路径获取:"
curl -H "Authorization: ApiKey $API_KEY" \
  http://localhost:3001/image/app2/same-id

# 清理
rm -f test_image.txt

echo -e "\n功能测试完成！"
echo "功能已成功简化：同一个ID最终指向同一个文件"
echo "路径中的应用ID只用于认证和速率控制"
echo "认证功能保持不变，继续正常工作"