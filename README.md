# 分布式图片缓存服务器

一个用Rust编写的高性能图片缓存服务器，支持表单上传和二进制上传，具有可配置的图片大小限制和有效期，支持分布式部署和内存淘汰机制。

## 功能特性

- **高性能**: 使用Rust编写，性能卓越
- **灵活上传**: 支持表单上传和二进制上传
- **可配置限制**: 图片大小限制、有效期、内存限制等
- **单端口多线程**: 高效处理并发请求
- **自动清理**: 自动清理过期图片
- **分布式支持**: 通过Redis实现分布式部署
- **认证机制**: 支持API密钥认证和权限控制
- **内存管理**: 支持内存淘汰机制，优先淘汰最早上传的图片
- **权限分离**: 读写权限分离，支持不同级别的访问控制
- **速率限制**: 支持应用级别的请求频率限制
- **JWT认证**: 支持JWT令牌认证
- **多认证方式**: 支持API密钥、JWT等多种认证方式

## 快速开始

### 环境要求

- Rust 1.70+
- Redis (可选，用于分布式部署)

### 运行服务器

```bash
# 使用默认配置
cargo run

# 使用自定义配置文件
cargo run -- --config /path/to/config.toml

# 使用环境变量配置
cp .env.example .env
# 编辑.env文件，填入实际的环境变量值
cargo run
```

## 配置

服务器支持通过配置文件和环境变量进行配置。推荐在生产环境中使用环境变量来存储敏感信息。

### 环境变量配置

1. 复制环境变量示例文件：
   ```bash
   cp .env.example .env
   ```

2. 编辑 `.env` 文件，填入实际的环境变量值：
   ```env
   # Redis配置
   REDIS_PASSWORD=your_redis_password_here
   REDIS_URL=redis://127.0.0.1:7000/
   REDIS_DB=0

   # 服务器配置
   SERVER_PORT=3001

   # API密钥配置
   API_KEY_DEFAULT=your_secure_api_key_here
   API_KEY_DMS=your_dms_api_key_here
   API_KEY_READONLY_APP=your_readonly_api_key_here
   API_KEY_LIMITED_APP=your_limited_api_key_here
   ```

3. 环境变量会覆盖配置文件中的对应设置，优先级：环境变量 > 配置文件 > 默认值

### 配置生效顺序

项目中的配置按照以下优先级顺序生效（优先级从高到低）：

1. **环境变量**（最高优先级）
   - 通过.env文件或系统环境变量设置
   - 会覆盖配置文件和默认值中的相同配置项
   - 示例：`REDIS_PASSWORD`、`SERVER_PORT`、`API_KEY_DEFAULT`等

2. **配置文件**（中等优先级）
   - 通过config.toml文件设置
   - 会覆盖默认值中的相同配置项
   - 在没有环境变量的情况下生效

3. **默认值**（最低优先级）
   - 代码中定义的默认配置
   - 在没有环境变量和配置文件设置的情况下生效

#### 配置加载流程

1. 系统首先尝试加载项目根目录下的.env文件
2. 然后读取config.toml配置文件（如果存在）
3. 最后用环境变量覆盖相应的配置项

#### 注意事项

- **环境变量命名规则**：
  - Redis配置：`REDIS_PASSWORD`、`REDIS_URL`、`REDIS_DB`
  - 服务器配置：`SERVER_PORT`
  - API密钥配置：`API_KEY_{APP_ID}`（应用ID中的连字符会被替换为下划线）
  
- **环境变量格式限制**：
  - 环境变量名称只能包含字母、数字和下划线
  - 不能使用连字符（-）或其他特殊字符
  - 例如：`API_KEY_READONLY_APP`是正确的，`API_KEY_READONLY-APP`是错误的

### 配置文件

创建 `config.toml` 文件：

```toml
# 服务器配置文件

[server]
port = 3001
worker_threads = 8

[cache]
max_image_size = "10M"     # 10MB maximum image size
image_ttl = 3600           # 1 hour in seconds
max_memory = "500M"        # 500MB maximum memory
eviction_enabled = true    # 是否启用内存淘汰机制，默认开启

[auth]
enabled = true             # 是否启用认证，默认开启
default_app_id = "default" # 默认应用ID，用于不带应用标识的请求
rate_limit = 1000          # 每小时请求限制

[[auth.apps]]
id = "default"
api_key = "YOUR_SECURE_API_KEY_HERE"  # 请使用强密码生成器生成安全的API密钥
name = "默认应用"
read_permission = true   # 读权限
write_permission = true  # 写权限
auth_methods = ["api_key"]  # 支持的认证方式

[[auth.apps]]
id = "test-app"
api_key = "YOUR_SECURE_API_KEY_HERE"  # 请使用强密码生成器生成安全的API密钥
name = "测试应用"
read_permission = true
write_permission = true
auth_methods = ["api_key"]

[[auth.apps]]
id = "readonly-app"
api_key = "YOUR_SECURE_API_KEY_HERE"  # 请使用强密码生成器生成安全的API密钥
name = "只读应用"
read_permission = true   # 只有读权限
write_permission = false # 无写权限
auth_methods = ["api_key"]

[[auth.apps]]
id = "limited-app"
api_key = "YOUR_SECURE_API_KEY_HERE"  # 请使用强密码生成器生成安全的API密钥
name = "限流应用"
read_permission = true
write_permission = true
rate_limit = 100  # 每小时100个请求限制（覆盖全局设置）
auth_methods = ["api_key"]

[redis]
enabled = false
url = "redis://127.0.0.1/"
password = ""
db = 0

[deployment]
mode = "standalone"
storage_mode = "memory"
redis_fallback_enabled = false
cluster_nodes = ["redis://127.0.0.1:7000/", "redis://127.0.0.1:7001/", "redis://127.0.0.1:7002/"]
```

### 配置项说明

#### 服务器配置 (server)
- `port`: 服务器端口，默认为3001
- `worker_threads`: 工作线程数，默认为CPU核心数

**环境变量覆盖**：
- `SERVER_PORT`: 覆盖服务器端口配置

#### 缓存配置 (cache)
- `max_image_size`: 最大图片大小，支持带单位的字符串格式（如"10M"、"100K"、"1G"），默认为10MB
- `image_ttl`: 图片有效期（秒），默认为1小时 (3600)
- `max_memory`: 最大内存限制，支持带单位的字符串格式（如"100M"、"1G"），默认为100MB
- `eviction_enabled`: 是否启用内存淘汰机制，默认为true（开启）

#### 认证配置 (auth)
- `enabled`: 是否启用认证，默认为true
- `default_app_id`: 默认应用ID，用于不带应用标识的请求
- `rate_limit`: 全局默认请求限制，单位为每小时请求数
- `jwt_secret`: JWT密钥，用于生成和验证JWT令牌

#### 应用配置 (auth.apps)
- `id`: 应用唯一标识
- `api_key`: API密钥
- `name`: 应用名称
- `read_permission`: 读权限
- `write_permission`: 写权限
- `rate_limit`: 应用级别的速率限制（可选）
- `auth_methods`: 支持的认证方式（可选：`api_key`、`jwt`、`oauth2`、`ip_whitelist`）
- `auth_enabled`: 是否为该应用启用认证（可选，默认为true）
- `jwt_ttl`: JWT令牌生存时间（秒）（可选，默认为3600秒）

**环境变量覆盖**：
- `API_KEY_{APP_ID}`: 覆盖指定应用的API密钥（APP_ID需要转换为大写，并将-替换为_）
  - 例如：应用ID为"readonly-app"，则环境变量为`API_KEY_READONLY_APP`

#### Redis配置 (redis)
- `enabled`: 是否启用Redis分布式缓存，默认为false
- `url`: Redis服务器地址，默认为本地Redis
- `password`: Redis密码（可选）
- `db`: Redis数据库编号，默认为0

**环境变量覆盖**：
- `REDIS_PASSWORD`: 覆盖Redis密码配置
- `REDIS_URL`: 覆盖Redis服务器地址
- `REDIS_DB`: 覆盖Redis数据库编号

#### 部署配置 (deployment)
- `mode`: 部署模式，可选"standalone"或"cluster"
- `storage_mode`: 单例模式下的存储方式，可选"memory"或"redis"
- `redis_fallback_enabled`: 是否启用Redis回退到内存存储，默认为false
- `cluster_nodes`: 集群模式下的节点列表

### 环境变量最佳实践

1. **安全性**：
   - 将 `.env` 文件添加到 `.gitignore` 中，避免将敏感信息提交到代码仓库
   - 使用强密码生成器生成API密钥和密码
   - 定期轮换敏感信息

2. **部署环境**：
   - 在生产环境中，使用容器编排工具（如Docker、Kubernetes）的密钥管理功能
   - 或者使用云服务提供商的密钥管理服务（如AWS Secrets Manager、Azure Key Vault）
   - 对于CI/CD流水线，使用流水线的密钥管理功能

3. **环境隔离**：
   - 为不同环境（开发、测试、生产）使用不同的环境变量
   - 使用环境前缀或命名约定来区分不同环境的配置

## API接口

### 认证方式

服务支持多种认证方式：

1. **Authorization头（推荐）**：
   ```
   Authorization: Bearer your_api_key
   ```
   或
   ```
   Authorization: ApiKey your_api_key
   ```

2. **X-API-Key头**：
   ```
   X-API-Key: your_api_key
   ```

3. **Cookie**：
   ```
   Cookie: api_key=your_api_key
   ```

### 认证错误响应

当认证失败时，服务器会返回相应的JSON格式错误信息：

1. **未提供API密钥**：
   ```
   HTTP/1.1 401 Unauthorized
   Content-Type: application/json
   
   {
     "error": "认证失败：未提供有效的API密钥"
   }
   ```

2. **无效API密钥**：
   ```
   HTTP/1.1 401 Unauthorized
   Content-Type: application/json
   
   {
     "error": "认证失败：无效的API密钥"
   }
   ```

3. **请求过于频繁**：
   ```
   HTTP/1.1 429 Too Many Requests
   Content-Type: application/json
   
   {
     "error": "请求过于频繁，请稍后重试"
   }
   ```

### 上传图片

#### 带应用标识的上传接口

```
POST /upload/{app_id}/{id}
Authorization: Bearer your_api_key
Content-Type: multipart/form-data

字段名: image 或 file
```

- `app_id`: 应用标识符，仅用于认证和权限验证，不影响存储
- `id`: 图片唯一标识符
- 请求头需要包含有效的API密钥

#### 不带应用标识的上传接口

```
POST /upload/{id}
Authorization: Bearer your_api_key
Content-Type: multipart/form-data

字段名: image 或 file
```

- `id`: 图片唯一标识符
- 请求头需要包含有效的API密钥

#### 自动生成ID的上传接口

```
POST /upload
Authorization: Bearer your_api_key
Content-Type: multipart/form-data

字段名: image 或 file
```

- 请求头需要包含有效的API密钥
- 系统会自动生成唯一的图片ID

所有上传接口的响应:
```json
{
  "id": "图片唯一标识符",
  "message": "图片上传成功"
}
```

### 获取图片

#### 带应用标识的获取接口

```
GET /image/{app_id}/{id}
Authorization: Bearer your_api_key
```

- `app_id`: 应用标识符，仅用于认证和权限验证，不影响存储
- `id`: 图片唯一标识符
- 请求头需要包含有效的API密钥

#### 不带应用标识的获取接口

```
GET /image/{id}
Authorization: Bearer your_api_key
```

- `id`: 图片唯一标识符
- 请求头需要包含有效的API密钥

**重要说明**：路径中的应用ID仅用于认证和速率控制，不影响实际的文件存储和检索。同一个ID总是指向同一个文件，无论使用哪个应用路径上传或获取。

## 认证机制

### 认证方式

服务支持多种认证方式：

1. **API密钥认证**（默认支持）
   - 通过Authorization头传递：`Authorization: Bearer your_api_key`
   - 通过ApiKey前缀传递：`Authorization: ApiKey your_api_key`
   - 通过X-API-Key头传递：`X-API-Key: your_api_key`
   - 通过Cookie传递：`Cookie: api_key=your_api_key`

2. **JWT令牌认证**（已支持）
   - 通过Authorization头传递：`Authorization: Bearer your_jwt_token`
   - JWT令牌中应包含应用ID信息，并使用配置的JWT密钥签名

3. **OAuth2认证**（计划支持）
   - 通过OAuth2流程获取访问令牌

4. **IP白名单认证**（计划支持）
   - 基于客户端IP地址的认证

### JWT令牌生成

系统提供了一个JWT令牌生成工具，可以用于测试和开发：

```bash
# 使用系统提供的工具生成JWT令牌
cargo run --bin generate-jwt -- --app-id your-app-id

# 或者使用示例脚本
cargo run --example jwt_generator
```

或者在代码中使用：

```rust
use image_cache_server::jwt_utils::generate_jwt_token;
use image_cache_server::config::Config;

let config = Config::from_file().unwrap();
let token = generate_jwt_token("your-app-id", &config).unwrap();
println!("JWT Token: {}", token);
```

### 权限控制

服务支持细粒度的权限控制：

- **读权限（read_permission）**：允许获取图片
- **写权限（write_permission）**：允许上传图片
- **应用级别速率限制**：可以为每个应用设置独立的请求频率限制

### 速率限制

服务支持基于应用的速率限制，默认每小时1000个请求：

```toml
[auth]
rate_limit = 1000  # 全局默认请求限制
```

> **安全提示**：
> - 请勿在生产环境中使用默认或示例API密钥
> - 建议使用强密码生成器生成至少32字符的随机API密钥
> - 定期轮换API密钥
> - 不要在客户端代码中硬编码API密钥
> - 配置文件中的敏感信息（如API密钥、数据库密码等）应设置适当的文件权限（如chmod 600）
> - 考虑使用环境变量或密钥管理服务存储敏感配置，而不是直接写入配置文件
> - 为不同用途的应用分配不同的权限（如只读应用、读写应用等）
> - 使用应用级别的速率限制来防止滥用
> - 定期审查和清理未使用的API密钥
> - 在生产环境中启用HTTPS以加密传输数据

## 内存淘汰机制

服务器支持内存淘汰机制，当内存使用超过限制时可以自动淘汰早期上传的图片来释放空间。

### 工作原理

- 使用LRU（最近最少使用）算法实现淘汰机制
- 优先淘汰最早上传的图片
- 可通过配置文件控制是否启用

### 内存管理策略

当 `eviction_enabled` 设置为 `true`（默认值）时：
- 超出内存限制时自动淘汰早期数据
- 继续接受新的图片上传请求

当 `eviction_enabled` 设置为 `false` 时：
- 超出内存限制时拒绝新的图片上传请求
- 返回错误信息提示内存不足

### 配置示例

```toml
[cache]
max_memory = "500M"        # 设置最大内存为500MB
eviction_enabled = true    # 启用内存淘汰机制
```

## 分布式部署

要启用分布式部署，请确保以下几点：

1. 安装并运行Redis服务器
2. 在config.toml中配置Redis或使用命令行参数：
   ```bash
   # 单例模式使用Redis存储
   cargo run -- --mode standalone --storage-mode redis --redis-url redis://your-redis-server:6379/
   
   # 集群模式
   cargo run -- --mode cluster --redis-url redis://your-redis-server:6379/
   ```
3. 在多个节点上部署服务器，使用相同的Redis配置

## 示例

### 上传图片

```bash
# 不带应用标识的上传（需要认证）
curl -H "Authorization: Bearer YOUR_API_KEY" \
     -F "image=@example.jpg" \
     http://localhost:3001/upload/my-image-id

# 带应用标识的上传（需要认证，但路径中的应用ID仅用于认证和速率控制）
curl -H "Authorization: Bearer YOUR_API_KEY" \
     -F "image=@example.jpg" \
     http://localhost:3001/upload/my-app/my-image-id

# 自动生成ID的上传（需要认证）
curl -H "Authorization: Bearer YOUR_API_KEY" \
     -F "image=@example.jpg" \
     http://localhost:3001/upload

# 使用JWT令牌上传
curl -H "Authorization: Bearer YOUR_JWT_TOKEN" \
     -F "image=@example.jpg" \
     http://localhost:3001/upload/my-image-id
```

### 获取图片

```bash
# 不带应用标识的获取（需要认证）
curl -H "Authorization: Bearer YOUR_API_KEY" \
     http://localhost:3001/image/my-image-id \
     -o retrieved_image.jpg

# 带应用标识的获取（需要认证，但路径中的应用ID仅用于认证和速率控制）
curl -H "Authorization: Bearer YOUR_API_KEY" \
     http://localhost:3001/image/my-app/my-image-id \
     -o retrieved_image.jpg

# 使用JWT令牌获取
curl -H "Authorization: Bearer YOUR_JWT_TOKEN" \
     http://localhost:3001/image/my-image-id \
     -o retrieved_image.jpg
```

## 客户端接入示例

### Java客户端接入

参见示例文件: `examples/java_client_example.md`

### Vue客户端接入

参见示例文件: `examples/vue_client_example.md`

**重要说明**: 路径中的应用ID仅用于认证和速率控制，不影响实际的文件存储和检索。同一个ID总是指向同一个文件，无论使用哪个应用路径上传或获取。

## 命令行参数

服务器支持以下命令行参数：

```bash
# 查看帮助信息
cargo run -- --help

# 指定配置文件
cargo run -- --config /path/to/config.toml

# 设置部署模式
cargo run -- --mode cluster
cargo run -- --mode standalone

# 设置存储模式（仅在単例模式下有效）
cargo run -- --storage-mode redis
cargo run -- --storage-mode memory

# 设置Redis连接信息
cargo run -- --redis-url redis://localhost:6379/ --redis-password mypassword

# 设置服务器端口
cargo run -- --port 3002
```

## JWT令牌生成工具

系统提供了一个便捷的JWT令牌生成工具：

```bash
# 生成指定应用的JWT令牌
cargo run --bin generate-jwt -- --app-id default

# 使用自定义配置文件
cargo run --bin generate-jwt -- --app-id default --config /path/to/config.toml
```

## 接入流程图

### 客户端接入流程

```mermaid
graph TD
    A[客户端应用] --> B{认证方式选择}
    B --> C[API密钥认证]
    B --> D[JWT令牌认证]
    C --> E[设置Authorization头]
    D --> E
    E --> F{操作类型}
    F --> G[上传图片]
    F --> H[获取图片]
    G --> I[POST /upload/{id}]
    G --> J[POST /upload/{app_id}/{id}]
    H --> K[GET /image/{id}]
    H --> L[GET /image/{app_id}/{id}]
    I --> M[图片缓存服务器]
    J --> M
    K --> M
    L --> M
    M --> N{认证验证}
    N --> O[权限检查]
    N --> P[速率限制检查]
    O --> Q[处理请求]
    P --> Q
    Q --> R[存储/检索图片]
    R --> S[返回响应]
    S --> A
```

### 服务端处理流程

```mermaid
graph TD
    A[接收请求] --> B[认证中间件]
    B --> C{认证方式}
    C --> D[API密钥认证]
    C --> E[JWT令牌认证]
    D --> F[验证API密钥]
    E --> G[验证JWT令牌]
    F --> H[应用权限检查]
    G --> H
    H --> I[速率限制检查]
    I --> J{请求类型}
    J --> K[上传请求]
    J --> L[获取请求]
    K --> M[解析图片数据]
    L --> N[查找图片]
    M --> O[存储图片]
    N --> P[返回图片]
    O --> Q[返回结果]
    P --> Q
    Q --> R[客户端]
```

## 交互时序图

### 上传图片时序图

```mermaid
sequenceDiagram
    participant C as 客户端
    participant S as 图片缓存服务器
    participant R as Redis/内存缓存

    C->>S: POST /upload/{id} (带Authorization头)
    S->>S: 认证中间件处理
    S->>S: 验证API密钥/JWT令牌
    S->>S: 检查应用权限
    S->>S: 检查速率限制
    S->>S: 解析图片数据
    S->>R: 存储图片 (key: id, value: 图片数据)
    R-->>S: 存储结果
    S->>C: 返回上传结果 {id: "图片ID", message: "上传成功"}
```

### 获取图片时序图

```mermaid
sequenceDiagram
    participant C as 客户端
    participant S as 图片缓存服务器
    participant R as Redis/内存缓存

    C->>S: GET /image/{id} (带Authorization头)
    S->>S: 认证中间件处理
    S->>S: 验证API密钥/JWT令牌
    S->>S: 检查应用权限
    S->>S: 检查速率限制
    S->>R: 查找图片 (key: id)
    R-->>S: 返回图片数据/空
    S->>S: 检查图片是否存在
    S->>C: 返回图片数据/404错误
```

## Vue调用接口示例

以下是在Vue应用中调用图片缓存服务器接口的示例：

### 1. 环境配置

在Vue项目的`.env`文件中配置服务器地址：

```env
VUE_APP_IMAGE_CACHE_SERVER=http://localhost:3001
```

### 2. 创建图片API服务

创建 `src/services/image-api.js`：

```javascript
import axios from 'axios';

// 创建axios实例
const imageCacheApi = axios.create({
  baseURL: process.env.VUE_APP_IMAGE_CACHE_SERVER,
  timeout: 60000, // 60秒超时
  headers: {
    'Content-Type': 'multipart/form-data'
  }
});

// 请求拦截器：为每个请求添加认证头
imageCacheApi.interceptors.request.use(
  (config) => {
    const apiKey = localStorage.getItem('api_key') || 'your_default_api_key';
    config.headers.Authorization = `Bearer ${apiKey}`;
    return config;
  },
  (error) => {
    return Promise.reject(error);
  }
);

// 响应拦截器：处理错误响应
imageCacheApi.interceptors.response.use(
  (response) => {
    return response;
  },
  (error) => {
    if (error.response) {
      // 服务器返回错误状态码
      console.error('API错误:', error.response.data);
      if (error.response.status === 401) {
        alert('认证失败: ' + (error.response.data?.error || '未提供有效的API密钥'));
      } else if (error.response.status === 429) {
        alert('请求过于频繁: ' + (error.response.data?.error || '请稍后重试'));
      } else {
        alert('服务器错误: ' + (error.response.data?.error || '请稍后重试'));
      }
    } else if (error.request) {
      // 请求已发出但没有收到响应
      console.error('网络错误:', error.request);
      alert('网络错误，请检查服务器连接');
    } else {
      // 其他错误
      console.error('请求错误:', error.message);
      alert('请求错误: ' + error.message);
    }
    return Promise.reject(error);
  }
);

export default imageCacheApi;
```

### 3. 图片上传组件

创建 `src/components/ImageUpload.vue`：

```vue
<template>
  <div class="image-upload">
    <div class="upload-area" @dragover.prevent="handleDragOver" @drop.prevent="handleDrop">
      <input type="file" ref="fileInput" @change="handleFileSelect" accept="image/*" style="display: none;">
      <button @click="$refs.fileInput.click()" class="upload-btn">选择文件</button>
      <p>或拖拽图片到此处</p>
    </div>

    <div v-if="uploading" class="uploading">
      <div class="progress-bar">
        <div class="progress" :style="{ width: uploadProgress + '%' }"></div>
      </div>
      <p>上传进度: {{ uploadProgress }}%</p>
    </div>

    <div v-if="uploadResult" class="result">
      <p v-if="uploadResult.success" class="success">
        上传成功！图片ID: {{ uploadResult.id }}
      </p>
      <p v-else class="error">
        上传失败: {{ uploadResult.message }}
      </p>
    </div>
  </div>
</template>

<script>
import imageCacheApi from '@/services/image-api';

export default {
  name: 'ImageUpload',
  data() {
    return {
      uploading: false,
      uploadProgress: 0,
      uploadResult: null
    };
  },
  methods: {
    handleFileSelect(event) {
      const file = event.target.files[0];
      if (file) {
        this.uploadImage(file);
      }
    },
    
    handleDragOver(event) {
      event.preventDefault();
    },
    
    handleDrop(event) {
      event.preventDefault();
      const file = event.dataTransfer.files[0];
      if (file && file.type.startsWith('image/')) {
        this.uploadImage(file);
      }
    },
    
    async uploadImage(file) {
      if (!file.type.startsWith('image/')) {
        this.uploadResult = { success: false, message: '请选择图片文件' };
        return;
      }

      this.uploading = true;
      this.uploadProgress = 0;
      this.uploadResult = null;

      const formData = new FormData();
      formData.append('image', file);

      try {
        const response = await imageCacheApi.post('/upload', formData, {
          onUploadProgress: (progressEvent) => {
            this.uploadProgress = Math.round(
              (progressEvent.loaded * 100) / progressEvent.total
            );
          }
        });

        this.uploadResult = {
          success: true,
          id: response.data.id,
          message: response.data.message
        };
      } catch (error) {
        this.uploadResult = {
          success: false,
          message: error.response?.data?.error || error.message
        };
      } finally {
        this.uploading = false;
      }
    }
  }
};
</script>

<style scoped>
.upload-area {
  border: 2px dashed #ccc;
  border-radius: 8px;
  padding: 40px;
  text-align: center;
  margin-bottom: 20px;
}

.upload-btn {
  background-color: #007bff;
  color: white;
  border: none;
  padding: 10px 20px;
  border-radius: 4px;
  cursor: pointer;
  margin-bottom: 10px;
}

.uploading {
  margin: 20px 0;
}

.progress-bar {
  width: 100%;
  height: 20px;
  background-color: #f0f0f0;
  border-radius: 10px;
  overflow: hidden;
}

.progress {
  height: 100%;
  background-color: #007bff;
  transition: width 0.3s ease;
}

.result {
  margin-top: 20px;
  padding: 10px;
  border-radius: 4px;
}

.success {
  color: #28a745;
}

.error {
  color: #dc3545;
}
</style>
```

### 4. 在img标签中直接显示图片

要在Vue组件的img标签中直接显示服务器上的图片，可以使用以下方式：

#### 方法一：直接使用带认证的URL

在Vue组件中，可以创建一个计算属性来生成带认证的图片URL：

```vue
<template>
  <div class="image-display">
    <img 
      :src="imageUrl" 
      :alt="imageId" 
      @load="onImageLoad" 
      @error="onImageError" 
      style="max-width: 100%; height: auto;"
    />
  </div>
</template>

<script>
export default {
  name: 'DirectImageDisplay',
  props: {
    imageId: {
      type: String,
      required: true
    }
  },
  data() {
    return {
      apiBaseUrl: process.env.VUE_APP_IMAGE_CACHE_SERVER,
      apiKey: localStorage.getItem('api_key') || 'your_default_api_key'
    };
  },
  computed: {
    imageUrl() {
      // 在URL中直接包含认证信息
      return `${this.apiBaseUrl}/image/${this.imageId}?token=${encodeURIComponent(this.apiKey)}`;
      // 或者使用Authorization头的方式（需要后端支持）
      // return `${this.apiBaseUrl}/image/${this.imageId}`;
    }
  },
  methods: {
    onImageLoad() {
      console.log('图片加载成功');
    },
    onImageError(error) {
      console.error('图片加载失败:', error);
    }
  }
};
</script>
```

#### 方法二：通过代理获取图片（推荐用于需要认证的场景）

如果图片需要认证才能访问，可以创建一个代理方法获取图片数据：

```vue
<template>
  <div class="image-display">
    <img 
      v-if="imageSrc" 
      :src="imageSrc" 
      :alt="imageId" 
      @load="onImageLoad" 
      @error="onImageError" 
      style="max-width: 100%; height: auto;"
    />
    <div v-else-if="loading" class="loading">
      <p>加载中...</p>
    </div>
    <div v-else-if="error" class="error">
      <p>{{ error }}</p>
    </div>
  </div>
</template>

<script>
import axios from 'axios';

export default {
  name: 'ProxyImageDisplay',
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
      apiBaseUrl: process.env.VUE_APP_IMAGE_CACHE_SERVER,
      apiKey: localStorage.getItem('api_key') || 'your_default_api_key'
    };
  },
  mounted() {
    this.loadImage();
  },
  methods: {
    async loadImage() {
      this.loading = true;
      this.error = null;

      try {
        // 使用axios获取图片blob数据
        const response = await axios.get(`${this.apiBaseUrl}/image/${this.imageId}`, {
          responseType: 'blob',
          headers: {
            'Authorization': `Bearer ${this.apiKey}`
          }
        });

        // 创建对象URL以在img标签中显示
        const blob = response.data;
        this.imageSrc = URL.createObjectURL(blob);
      } catch (error) {
        if (error.response) {
          if (error.response.status === 401) {
            this.error = '认证失败: ' + (error.response.data?.error || '未提供有效的API密钥');
          } else if (error.response.status === 404) {
            this.error = '图片不存在或已过期';
          } else if (error.response.status === 429) {
            this.error = '请求过于频繁，请稍后重试';
          } else {
            this.error = '获取图片失败: ' + (error.response.data?.error || '服务器错误');
          }
        } else {
          this.error = '网络错误: ' + error.message;
        }
        console.error('获取图片错误:', error);
      } finally {
        this.loading = false;
      }
    },
    onImageLoad() {
      console.log('图片加载成功');
    },
    onImageError(error) {
      console.error('图片加载失败:', error);
      this.error = '图片加载失败';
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

<style scoped>
.loading {
  text-align: center;
  padding: 20px;
}

.error {
  color: #dc3545;
  text-align: center;
  padding: 20px;
}
</style>
```

#### 方法三：创建可复用的图片组件

创建一个可复用的图片组件，支持自动认证和错误处理：

```vue
<template>
  <img 
    v-if="imageSrc" 
    :src="imageSrc" 
    :alt="alt"
    :title="title"
    v-bind="$attrs"
    @load="onLoad"
    @error="onError"
  />
  <div 
    v-else-if="showPlaceholder && !loading" 
    class="image-placeholder"
    :style="{ width: width, height: height }"
  >
    <div class="placeholder-content">
      <span>{{ placeholderText }}</span>
    </div>
  </div>
  <div v-else-if="loading" class="image-loading">
    <div class="spinner"></div>
  </div>
</template>

<script>
import axios from 'axios';

export default {
  name: 'AuthImage',
  inheritAttrs: false,
  props: {
    // 图片ID
    imageId: {
      type: String,
      required: true
    },
    // 图片应用ID（可选）
    appId: {
      type: String,
      default: null
    },
    // 替代文本
    alt: {
      type: String,
      default: ''
    },
    // 标题
    title: {
      type: String,
      default: ''
    },
    // 是否显示占位符
    showPlaceholder: {
      type: Boolean,
      default: true
    },
    // 占位符文本
    placeholderText: {
      type: String,
      default: '加载中...'
    },
    // 图片尺寸
    width: {
      type: String,
      default: 'auto'
    },
    height: {
      type: String,
      default: 'auto'
    }
  },
  data() {
    return {
      imageSrc: null,
      loading: false,
      error: null,
      apiBaseUrl: process.env.VUE_APP_IMAGE_CACHE_SERVER,
      apiKey: localStorage.getItem('api_key') || 'your_default_api_key'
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
      if (!this.imageId) return;

      this.loading = true;
      this.error = null;

      try {
        // 构造请求URL
        const url = this.appId 
          ? `${this.apiBaseUrl}/image/${this.appId}/${this.imageId}`
          : `${this.apiBaseUrl}/image/${this.imageId}`;

        // 获取图片数据
        const response = await axios.get(url, {
          responseType: 'blob',
          headers: {
            'Authorization': `Bearer ${this.apiKey}`
          }
        });

        // 创建对象URL
        const blob = response.data;
        this.imageSrc = URL.createObjectURL(blob);
      } catch (error) {
        this.handleError(error);
      } finally {
        this.loading = false;
      }
    },
    handleError(error) {
      // 清理之前的对象URL
      if (this.imageSrc) {
        URL.revokeObjectURL(this.imageSrc);
        this.imageSrc = null;
      }

      if (error.response) {
        switch (error.response.status) {
          case 401:
            console.error('认证失败:', error.response.data?.error || '未提供有效的API密钥');
            break;
          case 404:
            console.error('图片不存在:', this.imageId);
            break;
          case 429:
            console.error('请求过于频繁:', error.response.data?.error || '请稍后重试');
            break;
          default:
            console.error('服务器错误:', error.response.data?.error || error.message);
        }
      } else {
        console.error('网络错误:', error.message);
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
.image-placeholder {
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: #f8f9fa;
  border: 1px solid #dee2e6;
  border-radius: 4px;
}

.placeholder-content {
  text-align: center;
  color: #6c757d;
}

.image-loading {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 20px;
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
      width="300px"
      height="200px"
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

这三种方法可以根据具体需求选择使用：
- 方法一适用于图片不需要认证或可以通过URL参数传递认证信息的场景
- 方法二适用于需要认证的图片加载场景
- 方法三提供了可复用的组件，方便在多个地方使用

### 5. 在Vue应用中使用

在 `src/main.js` 中引入axios：

```javascript
import { createApp } from 'vue';
import App from './App.vue';
import axios from 'axios';

// 设置axios默认配置
axios.defaults.headers.common['Authorization'] = `Bearer your_api_key_here`;

createApp(App).mount('#app');
```

这些示例提供了在Vue应用中使用图片缓存服务器的完整实现，包括：
- 带认证的API调用
- 错误处理和用户反馈
- 图片上传和拖拽功能
- 图片获取和展示
- 进度条显示
- 防止内存泄漏

## 性能测试和基准测试

系统包含完整的性能测试和基准测试功能：

```bash
# 运行基准测试
cargo bench

# 查看测试报告
cat benchmark_summary.md
cat complete_benchmark_report.md
```

## 贡献

欢迎提交Issue和Pull Request来改进这个项目。

## 许可证

本项目采用MIT许可证 - 详情请见 [LICENSE](LICENSE) 文件。