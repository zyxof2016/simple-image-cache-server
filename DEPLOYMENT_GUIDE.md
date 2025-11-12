# 生产环境部署指南

## 1. 环境要求

### 1.1 系统要求
- **操作系统**: Linux (推荐 Ubuntu 20.04+, CentOS 7+, 或其他主流发行版)
- **内存**: 至少 2GB RAM (建议 4GB+，具体取决于缓存大小配置)
- **磁盘空间**: 至少 1GB 可用空间用于日志和临时文件
- **网络**: 稳定的网络连接 (用于下载依赖和与Redis集群通信)

### 1.2 软件依赖
- **Rust**: 1.70 或更高版本
  ```bash
  # 安装 rustup 和 Rust
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  source ~/.cargo/env
  rustc --version  # 验证安装
  ```
- **Redis**: 6.0 或更高版本 (如使用分布式存储)
  ```bash
  # Ubuntu/Debian
  sudo apt update
  sudo apt install redis-server
  
  # CentOS/RHEL
  sudo yum install redis
  # 或使用 dnf (较新版本)
  sudo dnf install redis
  ```
- **构建工具**: 
  ```bash
  # Ubuntu/Debian
  sudo apt install build-essential pkg-config libssl-dev
  
  # CentOS/RHEL
  sudo yum groupinstall "Development Tools"
  sudo yum install pkgconfig openssl-devel
  ```

## 2. 部署步骤

### 2.1 克隆和构建项目

```bash
# 1. 克隆代码库
git clone https://your-repo/image-cache-server.git
cd image-cache-server

# 2. 检出生产版本（如果有标签）
git checkout v1.0.0  # 替换为实际版本号

# 3. 构建生产版本
cargo build --release
```

### 2.2 配置生产环境

创建生产环境配置文件 `config.toml`：

```toml
# 生产环境配置文件

[server]
port = 3001
worker_threads = 0  # 0 表示使用 CPU 核心数

[cache]
max_image_size = "10M"     # 10MB 最大图片大小
image_ttl = 3600           # 1小时过期时间
max_memory = "2G"          # 2GB 最大内存 (根据服务器内存调整)
eviction_enabled = true    # 启用内存淘汰机制

[auth]
enabled = true             # 启用认证
default_app_id = "default" # 默认应用ID
rate_limit = 1000          # 默认每小时1000次请求限制
jwt_secret = "your-super-secret-jwt-token-with-32-chars-min"  # JWT密钥，建议使用强密码生成器生成

[[auth.apps]]
id = "production-app"
api_key = "YOUR_SECURE_API_KEY_HERE"  # 请使用强密码生成器生成安全的API密钥
name = "生产环境应用"
read_permission = true
write_permission = true
auth_enabled = true        # 是否为该应用启用认证
auth_methods = ["api_key", "jwt"]
jwt_ttl = 3600             # JWT令牌生存时间（秒），默认1小时

[[auth.apps]]
id = "readonly-app"
api_key = "YOUR_READONLY_API_KEY_HERE"
name = "只读应用"
read_permission = true
write_permission = false
auth_enabled = true        # 是否为该应用启用认证
auth_methods = ["api_key", "jwt"]
jwt_ttl = 1800             # JWT令牌生存时间（秒），30分钟

[redis]
enabled = true             # 生产环境建议启用Redis
url = "redis://redis-server:6379/"  # 替换为实际Redis地址
password = "your_redis_password"    # 如有密码
db = 0

[deployment]
mode = "standalone"        # 或 "cluster" 用于分布式部署
storage_mode = "redis"     # 生产环境建议使用Redis
redis_fallback_enabled = true  # 启用Redis回退到内存存储
```

### 2.3 配置安全和权限

```bash
# 1. 设置配置文件权限
chmod 600 config.toml

# 2. 创建专用用户运行服务
sudo useradd -r -s /bin/false image-cache-user

# 3. 将构建的二进制文件和配置文件设置适当所有权
sudo chown -R image-cache-user:image-cache-user /path/to/image-cache-server/
```

### 2.4 启动服务

#### 方法1: 使用 systemd (推荐)

创建 systemd 服务文件 `/etc/systemd/system/image-cache-server.service`：

```ini
[Unit]
Description=Image Cache Server
After=network.target
Wants=network.target

[Service]
Type=simple
User=image-cache-user
Group=image-cache-user
WorkingDirectory=/home/image-cache-user/image-cache-server
ExecStart=/home/image-cache-user/image-cache-server/target/release/image-cache-server --config /home/image-cache-user/image-cache-server/config.toml
Restart=always
RestartSec=10
StandardOutput=journal
StandardError=journal
SyslogIdentifier=image-cache-server

# 安全设置
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/tmp

[Install]
WantedBy=multi-user.target
```

启动服务：

```bash
# 1. 重新加载 systemd 配置
sudo systemctl daemon-reload

# 2. 启用服务开机自启
sudo systemctl enable image-cache-server

# 3. 启动服务
sudo systemctl start image-cache-server

# 4. 检查服务状态
sudo systemctl status image-cache-server
```

#### 方法2: 使用进程管理器 (如 supervisor)

安装 supervisor：

```bash
sudo apt install supervisor  # Ubuntu/Debian
sudo yum install supervisor  # CentOS/RHEL
```

创建 supervisor 配置文件 `/etc/supervisor/conf.d/image-cache-server.conf`：

```ini
[program:image-cache-server]
command=/home/image-cache-user/image-cache-server/target/release/image-cache-server --config /home/image-cache-user/image-cache-server/config.toml
directory=/home/image-cache-user/image-cache-server
user=image-cache-user
autostart=true
autorestart=true
redirect_stderr=true
stdout_logfile=/var/log/image-cache-server.log
```

启动 supervisor 服务：

```bash
sudo systemctl start supervisor
sudo supervisorctl reread
sudo supervisorctl update
sudo supervisorctl start image-cache-server
```

## 3. 部署配置详解

### 3.1 服务器配置
- `port`: 建议使用非默认端口 (3001)，避免与其他服务冲突
- `worker_threads`: 设置为 0 表示使用 CPU 核心数，或根据负载情况手动调整

### 3.2 缓存配置
- `max_memory`: 根据服务器可用内存设置，建议预留 50% 给系统和其他进程
- `max_image_size`: 设置合理的图片大小限制，平衡性能和存储需求
- `image_ttl`: 根据业务需求设置图片过期时间
- `eviction_enabled`: 生产环境建议启用，防止内存耗尽

### 3.3 认证配置
- `enabled`: 生产环境必须启用认证
- `jwt_secret`: JWT密钥，用于生成和验证JWT令牌
- 为不同应用分配不同的 API 密钥和权限级别
- 设置合理的速率限制
- 使用 `auth_enabled` 控制每个应用的认证开关
- 使用 `auth_methods` 配置每个应用支持的认证方式
- 使用 `jwt_ttl` 配置每个应用的JWT令牌生存时间（秒）

### 3.4 Redis 配置
- 配置持久化选项以防止数据丢失
- 设置密码保护
- 根据集群规模配置 Redis 集群

## 4. 监控和日志

### 4.1 日志配置
服务器将日志输出到标准输出，通过 systemd 或进程管理器收集。

查看服务日志：
```bash
# systemd 方式
sudo journalctl -u image-cache-server -f

# supervisor 方式
sudo tail -f /var/log/image-cache-server.log
```

### 4.2 性能监控
建议使用以下工具监控服务：

- **Prometheus + Grafana**: 收集和可视化性能指标
- **Redis 监控**: 使用 redis-cli 监控 Redis 状态
- **系统监控**: 监控内存使用、CPU 负载等系统指标

## 5. 常见问题及分析

### 5.1 启动失败
**问题**: 服务无法启动
**可能原因**:
1. 端口被占用
2. 配置文件格式错误
3. Redis 连接失败
4. 权限问题

**解决方案**:
```bash
# 检查端口占用
sudo netstat -tlnp | grep :3001

# 验证配置文件格式
cargo run -- --config config.toml

# 检查 Redis 连接
redis-cli -h your-redis-host -p 6379 ping

# 检查服务状态
sudo systemctl status image-cache-server
sudo journalctl -u image-cache-server -e
```

### 5.2 内存使用过高
**问题**: 服务内存使用持续增长
**可能原因**:
1. 没有启用内存淘汰机制
2. TTL 设置过长
3. 并发请求过高

**解决方案**:
```toml
# 确保启用了内存淘汰
[cache]
eviction_enabled = true
max_memory = "2G"  # 设置合理的内存限制
```

### 5.3 Redis 连接失败
**问题**: 无法连接到 Redis
**可能原因**:
1. Redis 服务未启动
2. 连接地址或密码错误
3. 网络问题

**解决方案**:
1. 检查 Redis 服务状态: `sudo systemctl status redis`
2. 验证连接地址和端口
3. 检查防火墙设置

### 5.4 认证失败
**问题**: 客户端无法通过认证
**可能原因**:
1. API 密钥错误
2. 认证头格式不正确
3. 应用权限设置不正确

**解决方案**:
- 检查 API 密钥是否正确
- 确保使用正确的认证头格式:
  ```
  Authorization: Bearer your_api_key
  ```
  或
  ```
  X-API-Key: your_api_key
  ```

### 5.5 性能问题
**问题**: 响应时间过长或吞吐量低
**解决方案**:
1. 调整 worker_threads 数量
2. 优化 Redis 配置
3. 考虑使用集群模式扩展
4. 检查网络延迟

## 6. 部署建议

### 6.1 安全建议
1. **API 密钥管理**:
   - 使用强密码生成器创建至少 32 字符的随机 API 密钥
   - 定期轮换 API 密钥
   - 不要在客户端代码中硬编码 API 密钥

2. **网络配置**:
   - 使用防火墙限制访问端口
   - 考虑使用反向代理 (如 Nginx) 添加额外安全层
   - 启用 HTTPS/TLS (需要额外配置)

3. **文件权限**:
   - 配置文件设置为 600 权限
   - 使用专用用户运行服务
   - 限制对敏感文件的访问

### 6.2 性能优化
1. **内存配置**:
   - 根据服务器内存合理设置 max_memory
   - 启用内存淘汰机制防止 OOM
   - 定期监控内存使用情况

2. **Redis 优化**:
   - 配置 Redis 持久化策略
   - 使用 Redis 集群提高可用性
   - 调整 Redis 内存淘汰策略

3. **部署策略**:
   - 使用负载均衡器部署多个实例
   - 考虑使用 Docker 容器化部署
   - 实施蓝绿部署或滚动更新策略

### 6.3 备份和恢复
1. **配置文件备份**:
   - 定期备份配置文件
   - 使用版本控制系统管理配置

2. **数据备份**:
   - 如使用 Redis 持久化，定期备份 RDB 文件
   - 制定灾难恢复计划

## 7. 客户端接入示例

### 7.1 上传图片

```bash
# 使用 cURL 上传 (API密钥认证)
curl -X POST \
  -H "Authorization: Bearer YOUR_API_KEY" \
  -F "image=@/path/to/your/image.jpg" \
  "http://your-server:3001/upload/image-id"

# 使用 cURL 上传 (JWT认证)
curl -X POST \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -F "image=@/path/to/your/image.jpg" \
  "http://your-server:3001/upload/image-id"
```

### 7.2 JWT令牌生成和使用

#### 7.2.1 生成JWT令牌
系统提供了一个JWT令牌生成工具：

```bash
# 使用系统提供的工具生成JWT令牌
cargo run --bin generate-jwt -- --app-id your-app-id
```

或者在代码中使用：

```rust
use image_cache_server::jwt_utils::generate_jwt_token;
use image_cache_server::config::Config;

let config = Config::from_file().unwrap();
let token = generate_jwt_token("your-app-id", &config).unwrap();
println!("JWT Token: {}", token);
```

#### 7.2.2 使用JWT令牌进行认证
JWT令牌可以用于替代API密钥进行认证：

```bash
# 使用JWT令牌进行GET请求
curl -H "Authorization: Bearer YOUR_JWT_TOKEN" \
     "http://your-server:3001/image/image-id"

# 使用JWT令牌进行POST请求
curl -X POST \
     -H "Authorization: Bearer YOUR_JWT_TOKEN" \
     -F "image=@/path/to/image.jpg" \
     "http://your-server:3001/upload/new-image"
```

Python示例：
```python
import requests

def upload_with_jwt(server_url, jwt_token, image_path, image_id):
    headers = {
        'Authorization': f'Bearer {jwt_token}'
    }
    
    with open(image_path, 'rb') as f:
        files = {'image': f}
        response = requests.post(
            f'{server_url}/upload/{image_id}',
            headers=headers,
            files=files
        )
    
    return response.json()

# 使用示例
result = upload_with_jwt(
    'http://your-server:3001',
    'YOUR_JWT_TOKEN',
    '/path/to/image.jpg',
    'my-image-id'
)
print(result)
```

```python
# Python 示例
import requests

def upload_image(server_url, api_key, image_path, image_id):
    headers = {
        'Authorization': f'Bearer {api_key}'
    }
    
    with open(image_path, 'rb') as f:
        files = {'image': f}
        response = requests.post(
            f'{server_url}/upload/{image_id}',
            headers=headers,
            files=files
        )
    
    return response.json()

# 使用示例
result = upload_image(
    'http://your-server:3001',
    'YOUR_API_KEY',
    '/path/to/image.jpg',
    'my-image-id'
)
print(result)
```

```javascript
// Node.js 示例
const axios = require('axios');
const FormData = require('form-data');
const fs = require('fs');

async function uploadImage(serverUrl, apiKey, imagePath, imageId) {
    const form = new FormData();
    form.append('image', fs.createReadStream(imagePath));
    
    try {
        const response = await axios.post(
            `${serverUrl}/upload/${imageId}`,
            form,
            {
                headers: {
                    ...form.getHeaders(),
                    'Authorization': `Bearer ${apiKey}`
                }
            }
        );
        
        return response.data;
    } catch (error) {
        console.error('Upload failed:', error.response?.data || error.message);
        throw error;
    }
}

// 使用示例
uploadImage(
    'http://your-server:3001',
    'YOUR_API_KEY',
    './path/to/image.jpg',
    'my-image-id'
).then(result => {
    console.log(result);
});
```

### 7.2 在Vue中直接在img标签显示图片

在 Vue 应用中，可以直接在 img 标签的 src 属性中使用图片缓存服务器的 URL 来显示图片：

**重要更新**: 最新版本的功能已经简化，路径中的应用ID仅用于认证和速率控制，不影响实际的文件存储和检索。同一个ID总是指向同一个文件，无论使用哪个应用路径上传或获取。

这意味着：
- `GET /image/{app_id}/{id}` 和 `GET /image/{id}` 都会获取同一个文件，只要ID相同
- 路径中的应用ID用于认证和权限验证，但不区分存储空间
- 文件存储不再区分应用，简化了管理

#### 方法一：使用对象URL（推荐）

```vue
<template>
  <div>
    <img 
      v-if="imageSrc" 
      :src="imageSrc" 
      alt="服务器图片" 
      style="max-width: 100%; height: auto;"
    />
    <div v-else-if="loading">加载中...</div>
    <div v-else-if="error">{{ error }}</div>
  </div>
</template>

<script>
import axios from 'axios';

export default {
  name: 'ImageViewer',
  props: {
    imageId: {
      type: String,
      required: true
    }
  },
  data() {
    return {
      imageSrc: null,
      loading: false,
      error: null,
      serverUrl: 'http://your-server:3001',
      apiKey: 'YOUR_API_KEY'
    };
  },
  async mounted() {
    await this.loadImage();
  },
  methods: {
    async loadImage() {
      this.loading = true;
      this.error = null;
      
      try {
        const response = await axios.get(
          `${this.serverUrl}/image/${this.imageId}`,
          {
            responseType: 'blob',
            headers: {
              'Authorization': `Bearer ${this.apiKey}`
            }
          }
        );
        
        // 创建对象URL以在img标签中显示
        this.imageSrc = URL.createObjectURL(response.data);
      } catch (error) {
        this.error = error.response?.data?.error || '加载图片失败';
      } finally {
        this.loading = false;
      }
    }
  },
  beforeUnmount() {
    // 清理对象URL以避免内存泄漏
    if (this.imageSrc) {
      URL.revokeObjectURL(this.imageSrc);
    }
  }
};
</script>
```

#### 方法二：创建可复用的图片组件

创建一个可复用的Vue组件来处理认证图片显示：

```vue
<!-- src/components/AuthImage.vue -->
<template>
  <img 
    v-if="imageSrc" 
    :src="imageSrc" 
    :alt="alt"
    v-bind="$attrs"
    @load="onLoad"
    @error="onError"
  />
  <div v-else-if="loading" class="image-loading">
    <div class="spinner"></div>
  </div>
  <div v-else-if="error" class="image-error">
    {{ error }}
  </div>
</template>

<script>
import axios from 'axios';

export default {
  name: 'AuthImage',
  inheritAttrs: false,
  props: {
    imageId: {
      type: String,
      required: true
    },
    appId: {
      type: String,
      default: null
    },
    alt: {
      type: String,
      default: ''
    },
    serverUrl: {
      type: String,
      default: 'http://localhost:3001'
    },
    apiKey: {
      type: String,
      default: 'YOUR_API_KEY'
    }
  },
  data() {
    return {
      imageSrc: null,
      loading: false,
      error: null
    };
  },
  watch: {
    imageId: {
      handler() {
        this.loadImage();
      },
      immediate: true
    }
  },
  methods: {
    async loadImage() {
      if (!this.imageId) {
        this.imageSrc = null;
        return;
      }

      this.loading = true;
      this.error = null;

      try {
        const url = this.appId 
          ? `${this.serverUrl}/image/${this.appId}/${this.imageId}`
          : `${this.serverUrl}/image/${this.imageId}`;

        const response = await axios.get(url, {
          responseType: 'blob',
          headers: {
            'Authorization': `Bearer ${this.apiKey}`
          }
        });

        this.imageSrc = URL.createObjectURL(response.data);
      } catch (error) {
        if (this.imageSrc) {
          URL.revokeObjectURL(this.imageSrc);
          this.imageSrc = null;
        }
        
        if (error.response) {
          switch (error.response.status) {
            case 401:
              this.error = '认证失败: ' + (error.response.data?.error || '未提供有效的API密钥');
              break;
            case 404:
              this.error = '图片不存在或已过期';
              break;
            case 429:
              this.error = '请求过于频繁，请稍后重试';
              break;
            default:
              this.error = '加载图片失败: ' + (error.response.data?.error || '服务器错误');
          }
        } else {
          this.error = '网络错误: ' + error.message;
        }
      } finally {
        this.loading = false;
      }
    },
    onLoad(event) {
      this.$emit('load', event);
    },
    onError(event) {
      this.$emit('error', event);
    }
  },
  beforeUnmount() {
    if (this.imageSrc) {
      URL.revokeObjectURL(this.imageSrc);
    }
  }
};
</script>

<style scoped>
.image-loading {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 100px;
}

.spinner {
  width: 20px;
  height: 20px;
  border: 2px solid #f3f3f3;
  border-top: 2px solid #007bff;
  border-radius: 50%;
  animation: spin 1s linear infinite;
}

@keyframes spin {
  0% { transform: rotate(0deg); }
  100% { transform: rotate(360deg); }
}

.image-error {
  color: #dc3545;
  text-align: center;
  padding: 20px;
  border: 1px dashed #dc3545;
  border-radius: 4px;
}
</style>
```

使用方法：
```vue
<template>
  <div>
    <!-- 基本用法 -->
    <AuthImage 
      image-id="my-image-id" 
      alt="我的图片"
      @load="onImageLoad"
      @error="onImageError"
    />
    
    <!-- 带应用ID的图片 -->
    <AuthImage 
      image-id="another-image-id"
      app-id="my-app"
      alt="应用图片"
    />
  </div>
</template>

<script>
import AuthImage from '@/components/AuthImage.vue';

export default {
  components: {
    AuthImage
  },
  methods: {
    onImageLoad(event) {
      console.log('图片加载成功');
    },
    onImageError(event) {
      console.log('图片加载失败');
    }
  }
};
</script>
```

## 8. Vue 客户端接入示例

### 8.1 在 img 标签中直接显示图片

在 Vue 应用中，可以直接在 img 标签的 src 属性中使用图片缓存服务器的 URL 来显示图片：

```vue
<template>
  <div class="image-gallery">
    <!-- 直接在img标签中显示图片 -->
    <div v-for="imageId in imageIds" :key="imageId" class="image-item">
      <img 
        :src="getImageUrl(imageId)" 
        :alt="`Image ${imageId}`"
        @error="handleImageError"
        @load="handleImageLoad"
        class="image"
      />
      <p>图片ID: {{ imageId }}</p>
    </div>
    
    <!-- 动态图片显示 -->
    <div class="dynamic-image">
      <input v-model="currentImageId" placeholder="输入图片ID" />
      <img 
        v-if="currentImageId" 
        :src="getImageUrl(currentImageId)" 
        :alt="`Dynamic Image ${currentImageId}`"
        @error="handleImageError"
        @load="handleImageLoad"
        class="image"
      />
    </div>
  </div>
</template>

<script>
export default {
  name: 'ImageGallery',
  data() {
    return {
      // 预定义的图片ID列表
      imageIds: ['image1', 'image2', 'image3'],
      // 动态图片ID
      currentImageId: '',
      // 服务器基础URL
      serverBaseUrl: process.env.VUE_APP_IMAGE_CACHE_SERVER || 'http://localhost:3001'
    };
  },
  methods: {
    // 构建图片URL
    getImageUrl(imageId) {
      // 如果需要认证，可以在URL中添加参数（如果服务器支持）
      // 或者使用请求头认证（需要通过代理或其他方式处理）
      return `${this.serverBaseUrl}/image/${imageId}`;
    },
    
    // 图片加载成功处理
    handleImageLoad(event) {
      console.log('图片加载成功:', event.target.src);
      event.target.style.opacity = 1;
    },
    
    // 图片加载失败处理
    handleImageError(event) {
      console.error('图片加载失败:', event.target.src);
      // 设置默认图片或显示错误信息
      event.target.src = '/path/to/default-image.png';
      // 或者显示错误信息
      // event.target.style.display = 'none';
      // this.$el.querySelector(`[alt="${event.target.alt}"] + p`).textContent = '图片加载失败';
    }
  }
};
</script>

<style scoped>
.image-gallery {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: 20px;
  padding: 20px;
}

.image-item, .dynamic-image {
  text-align: center;
}

.image {
  max-width: 100%;
  max-height: 300px;
  border-radius: 8px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.1);
  transition: opacity 0.3s ease;
  opacity: 0;
}

.image-item p {
  margin-top: 10px;
  font-size: 14px;
  color: #666;
}

.dynamic-image input {
  margin-bottom: 10px;
  padding: 8px;
  border: 1px solid #ddd;
  border-radius: 4px;
  width: 200px;
}
</style>
```

### 8.2 处理需要认证的图片请求

如果服务器需要认证，可以使用以下方法：

#### 方法1: 使用代理（推荐）

在 `vue.config.js` 中配置代理：

```javascript
// vue.config.js
module.exports = {
  devServer: {
    proxy: {
      '/api/images': {
        target: 'http://localhost:3001',
        changeOrigin: true,
        pathRewrite: {
          '^/api/images': '/image'
        }
      }
    }
  }
};
```

然后在Vue组件中使用：

```vue
<template>
  <img 
    :src="`/api/images/${imageId}`" 
    :alt="`Image ${imageId}`"
    @error="handleImageError"
    class="image"
  />
</template>
```

#### 方法2: 预先获取图片数据

```vue
<template>
  <img 
    v-if="imageBlobUrl" 
    :src="imageBlobUrl" 
    :alt="`Image ${imageId}`"
    @error="handleImageError"
    class="image"
  />
  <div v-else class="loading">加载中...</div>
</template>

<script>
import axios from 'axios';

export default {
  name: 'AuthenticatedImage',
  props: {
    imageId: {
      type: String,
      required: true
    }
  },
  data() {
    return {
      imageBlobUrl: null,
      serverBaseUrl: process.env.VUE_APP_IMAGE_CACHE_SERVER || 'http://localhost:3001',
      // 支持API密钥或JWT令牌认证
      authType: 'jwt', // 'api_key' 或 'jwt'
      apiKey: localStorage.getItem('api_key') || 'your_api_key',
      jwtToken: localStorage.getItem('jwt_token') || 'your_jwt_token'
    };
  },
  async mounted() {
    await this.fetchImage();
  },
  beforeUnmount() {
    // 清理Blob URL以避免内存泄漏
    if (this.imageBlobUrl) {
      URL.revokeObjectURL(this.imageBlobUrl);
    }
  },
  methods: {
    async fetchImage() {
      try {
        // 根据认证类型设置认证头
        const headers = {};
        if (this.authType === 'api_key') {
          headers['Authorization'] = `Bearer ${this.apiKey}`;
        } else if (this.authType === 'jwt') {
          headers['Authorization'] = `Bearer ${this.jwtToken}`;
        }
        
        const response = await axios.get(`${this.serverBaseUrl}/image/${this.imageId}`, {
          headers,
          responseType: 'blob'
        });
        
        // 创建Blob URL
        this.imageBlobUrl = URL.createObjectURL(response.data);
      } catch (error) {
        console.error('获取图片失败:', error);
        this.handleImageError();
      }
    },
    
    handleImageError() {
      console.error('图片加载失败');
      // 可以设置默认图片
      // this.imageBlobUrl = '/path/to/default-image.png';
    }
  }
};
</script>
```

### 8.3 完整的图片管理组件

```vue
<template>
  <div class="image-manager">
    <div class="upload-section">
      <h3>上传新图片</h3>
      <input type="file" @change="handleFileUpload" accept="image/*" />
    </div>
    
    <div class="gallery-section">
      <h3>图片库</h3>
      <div class="image-grid">
        <div v-for="image in images" :key="image.id" class="image-card">
          <!-- 直接显示图片 -->
          <img 
            :src="getImageUrl(image.id)" 
            :alt="image.name"
            @error="handleImageError"
            class="thumbnail"
          />
          <div class="image-info">
            <p>{{ image.name }}</p>
            <p class="image-id">ID: {{ image.id }}</p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import axios from 'axios';

export default {
  name: 'ImageManager',
  data() {
    return {
      images: [
        { id: 'image1', name: '示例图片1' },
        { id: 'image2', name: '示例图片2' },
        { id: 'image3', name: '示例图片3' }
      ],
      serverBaseUrl: process.env.VUE_APP_IMAGE_CACHE_SERVER || 'http://localhost:3001',
      apiKey: localStorage.getItem('api_key') || 'your_api_key'
    };
  },
  methods: {
    getImageUrl(imageId) {
      return `${this.serverBaseUrl}/image/${imageId}`;
    },
    
    handleImageError(event) {
      console.error('图片加载失败:', event.target.src);
      // 设置默认图片
      event.target.src = 'data:image/svg+xml;base64,PHN2ZyB3aWR0aD0iMTAwIiBoZWlnaHQ9IjEwMCIgeG1sbnM9Imh0dHA6Ly93d3cudzMub3JnLzIwMDAvc3ZnIj48cmVjdCB3aWR0aD0iMTAwIiBoZWlnaHQ9IjEwMCIgZmlsbD0iI2NjYyIvPjx0ZXh0IHg9IjUwIiB5PSI1NSIgZm9udC1zaXplPSIxMiIgdGV4dC1hbmNob3I9Im1pZGRsZSIgZmlsbD0iIzk5OSI+44CC5LmL55qE56S6PC90ZXh0Pjwvc3ZnPg==';
    },
    
    async handleFileUpload(event) {
      const file = event.target.files[0];
      if (!file) return;
      
      const formData = new FormData();
      formData.append('image', file);
      
      try {
        const response = await axios.post(`${this.serverBaseUrl}/upload`, formData, {
          headers: {
            'Authorization': `Bearer ${this.apiKey}`,
            'Content-Type': 'multipart/form-data'
          }
        });
        
        // 添加新上传的图片到列表
        this.images.push({
          id: response.data.id,
          name: file.name
        });
        
        alert('图片上传成功！');
      } catch (error) {
        console.error('上传失败:', error);
        alert('图片上传失败: ' + (error.response?.data?.error || error.message));
      }
    }
  }
};
</script>

<style scoped>
.image-manager {
  padding: 20px;
}

.upload-section {
  margin-bottom: 30px;
  padding: 20px;
  border: 1px solid #eee;
  border-radius: 8px;
}

.gallery-section h3 {
  margin-bottom: 20px;
}

.image-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
  gap: 20px;
}

.image-card {
  border: 1px solid #eee;
  border-radius: 8px;
  overflow: hidden;
  box-shadow: 0 2px 8px rgba(0,0,0,0.1);
}

.thumbnail {
  width: 100%;
  height: 150px;
  object-fit: cover;
}

.image-info {
  padding: 10px;
}

.image-id {
  font-size: 12px;
  color: #999;
}
</style>
```

这些Vue示例展示了如何在img标签中直接显示图片缓存服务器中的图片，包括处理认证、错误处理和完整的图片管理功能。

## 9. 集群部署 (可选)

对于高可用和高并发场景，可以配置集群部署：

### 9.1 Redis 集群配置
```toml
[deployment]
mode = "cluster"
storage_mode = "redis"

[deployment.cluster_nodes]
# 配置 Redis 集群节点
nodes = [
    "redis://node1:7000/",
    "redis://node2:7000/",
    "redis://node3:7000/"
]
```

### 9.2 负载均衡配置 (Nginx 示例)
```nginx
upstream image_cache_servers {
    server 192.168.1.10:3001;
    server 192.168.1.11:3001;
    server 192.168.1.12:3001;
}

server {
    listen 80;
    server_name your-domain.com;

    location / {
        proxy_pass http://image_cache_servers;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

## 10. 维护和升级

### 10.1 定期维护
1. 检查日志文件大小
2. 监控内存和 CPU 使用情况
3. 验证 Redis 连接状态
4. 检查配置文件权限

### 10.2 版本升级
1. 备份当前配置和数据
2. 下载新版本代码
3. 重新构建
4. 测试新版本功能
5. 使用蓝绿部署或滚动更新策略部署新版本

### 10.3 故障恢复
1. 检查服务状态和日志
2. 验证 Redis 连接
3. 检查系统资源使用情况
4. 如有必要，回滚到之前稳定版本

## 11. JWT令牌管理最佳实践

### 11.1 JWT密钥安全
- 使用强随机数生成器创建至少32字符的JWT密钥
- 定期轮换JWT密钥（建议每90天）
- 将JWT密钥存储在安全的密钥管理系统中
- 不要在代码或配置文件中硬编码JWT密钥

### 11.2 JWT令牌生命周期管理
- 为不同应用设置合适的JWT令牌生存时间
- 使用较短的JWT令牌生存时间以提高安全性
- 实现JWT令牌刷新机制（如果需要长期访问）

### 11.3 JWT令牌使用示例
```bash
# 生成JWT令牌
cargo run --bin generate-jwt -- --app-id default

# 使用JWT令牌上传图片
curl -H "Authorization: Bearer eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9..." \
     -F "image=@example.jpg" \
     http://localhost:3001/upload/my-image

# 使用JWT令牌获取图片
curl -H "Authorization: Bearer eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9..." \
     http://localhost:3001/image/my-image \
     -o downloaded_image.jpg
```

## 12. 系统架构图

### 12.1 整体架构

```mermaid
graph TB
    subgraph "客户端层"
        A[Web应用]
        B[移动应用]
        C[桌面应用]
        D[后端服务]
    end

    subgraph "负载均衡层"
        E[负载均衡器/Nginx]
    end

    subgraph "应用服务层"
        F[图片缓存服务器1]
        G[图片缓存服务器2]
        H[图片缓存服务器N]
    end

    subgraph "存储层"
        I[Redis集群]
        J[内存缓存]
    end

    subgraph "监控层"
        K[Prometheus]
        L[Grafana]
        M[日志收集系统]
    end

    A --> E
    B --> E
    C --> E
    D --> E
    E --> F
    E --> G
    E --> H
    F --> I
    F --> J
    G --> I
    G --> J
    H --> I
    H --> J
    F --> K
    G --> K
    H --> K
    K --> L
    F --> M
    G --> M
    H --> M
```

### 12.2 数据流图

```mermaid
graph LR
    A[客户端] --> B{认证检查}
    B --> C[权限验证]
    C --> D[速率限制]
    D --> E{请求类型}
    E --> F[上传图片]
    E --> G[获取图片]
    F --> H[存储到缓存]
    G --> I[从缓存获取]
    H --> J[返回结果]
    I --> J
    J --> A
```

### 12.3 存储架构

```mermaid
graph TD
    A[图片缓存服务器] --> B{部署模式}
    B --> C[单例模式]
    B --> D[集群模式]
    C --> E{存储方式}
    E --> F[内存存储]
    E --> G[Redis存储]
    G --> H[Redis回退机制]
    D --> I[Redis集群]
    I --> J[分片存储]
    J --> K[数据复制]
```

## 13. 性能优化建议

### 13.1 缓存优化
1. 合理设置内存限制和淘汰策略
2. 根据访问频率优化Redis键值分布
3. 使用合适的TTL策略

### 13.2 网络优化
1. 使用HTTP/2提升传输效率
2. 启用Gzip压缩减少传输数据
3. 配置合适的超时时间

### 13.3 并发处理
1. 调整工作线程数以匹配CPU核心数
2. 优化异步处理流程
3. 使用连接池管理Redis连接