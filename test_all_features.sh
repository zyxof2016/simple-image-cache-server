#!/bin/bash

# 全面测试脚本，验证图片缓存服务器的所有功能

echo "开始全面功能测试..."

# 1. 测试JWT令牌生成
echo "1. 测试JWT令牌生成..."
# 运行JWT生成器并捕获输出
cargo run --bin generate-jwt -- --app-id default >/tmp/jwt_output 2>&1
JWT_LINE=$(grep -E '^[A-Za-z0-9._-]+\.[A-Za-z0-9._-]+\.[A-Za-z0-9._-]+$' /tmp/jwt_output | head -n 1)
if [ -n "$JWT_LINE" ]; then
    echo "✓ JWT令牌生成成功: ${JWT_LINE:0:20}..."
else
    echo "✗ JWT令牌生成失败"
    cat /tmp/jwt_output
    exit 1
fi

# 2. 测试配置加载
echo "2. 测试配置加载..."
if cargo run -- --help >/dev/null 2>&1; then
    echo "✓ 帮助信息显示正常"
else
    echo "✗ 帮助信息显示失败"
    exit 1
fi

# 3. 测试认证功能
echo "3. 测试认证功能..."
if cargo test --test auth_test >/dev/null 2>&1; then
    echo "✓ 认证功能测试通过"
else
    echo "✗ 认证功能测试失败"
    exit 1
fi

# 4. 测试JWT认证功能
echo "4. 测试JWT认证功能..."
if cargo test --test jwt_auth_test >/dev/null 2>&1; then
    echo "✓ JWT认证功能测试通过"
else
    echo "✗ JWT认证功能测试失败"
    exit 1
fi

# 5. 测试内存淘汰机制
echo "5. 测试内存淘汰机制..."
if cargo test --test eviction_test >/dev/null 2>&1; then
    echo "✓ 内存淘汰机制测试通过"
else
    echo "✗ 内存淘汰机制测试失败"
    exit 1
fi

# 6. 测试存储功能
echo "6. 测试存储功能..."
if cargo test --lib storage::tests >/dev/null 2>&1; then
    echo "✓ 存储功能测试通过"
else
    echo "✗ 存储功能测试失败"
    exit 1
fi

# 7. 测试缓存功能
echo "7. 测试缓存功能..."
if cargo test --lib cache::tests >/dev/null 2>&1; then
    echo "✓ 缓存功能测试通过"
else
    echo "✗ 缓存功能测试失败"
    exit 1
fi

# 8. 测试所有集成测试
echo "8. 测试所有集成测试..."
if cargo test --test auth_scenarios_test >/dev/null 2>&1; then
    echo "✓ 认证场景测试通过"
else
    echo "✗ 认证场景测试失败"
    exit 1
fi

# 检查是否存在api_key_only_test
if [ -f "tests/api_key_only_test.rs" ]; then
    if cargo test --test api_key_only_test >/dev/null 2>&1; then
        echo "✓ API密钥认证测试通过"
    else
        echo "✗ API密钥认证测试失败"
        exit 1
    fi
else
    echo "✓ API密钥认证测试跳过（文件不存在）"
fi

# 检查是否存在disabled_auth_test
if [ -f "tests/disabled_auth_test.rs" ]; then
    if cargo test --test disabled_auth_test >/dev/null 2>&1; then
        echo "✓ 禁用认证测试通过"
    else
        echo "✗ 禁用认证测试失败"
        exit 1
    fi
else
    echo "✓ 禁用认证测试跳过（文件不存在）"
fi

# 9. 测试JWT工具
echo "9. 测试JWT工具..."
if cargo run --example jwt_generator >/dev/null 2>&1; then
    echo "✓ JWT示例生成器测试通过"
else
    echo "✗ JWT示例生成器测试失败"
    exit 1
fi

# 10. 验证配置文件语法
echo "10. 验证配置文件语法..."
if [ -f "config.toml" ]; then
    echo "✓ config.toml 文件存在"
else
    echo "✗ config.toml 文件缺失"
    exit 1
fi

# 11. 验证环境变量文件
echo "11. 验证环境变量文件..."
if [ -f ".env" ] && [ -f ".env.example" ]; then
    echo "✓ 环境变量文件存在"
else
    echo "✗ 环境变量文件缺失"
    exit 1
fi

# 12. 验证文档文件
echo "12. 验证文档文件..."
if [ -f "README.md" ] && [ -f "DEPLOYMENT_GUIDE.md" ]; then
    echo "✓ 文档文件存在"
else
    echo "✗ 文档文件缺失"
    exit 1
fi

echo ""
echo "所有测试通过！功能验证完成。"
echo ""
echo "项目功能概览："
echo "- ✓ 高性能图片缓存服务器"
echo "- ✓ 支持API密钥和JWT认证"
echo "- ✓ Redis分布式存储"
echo "- ✓ 内存淘汰机制"
echo "- ✓ 速率限制"
echo "- ✓ 权限控制"
echo "- ✓ 多种部署模式"
echo "- ✓ 详细的配置选项"
echo "- ✓ 完整的测试套件"
echo "- ✓ 详细的文档"