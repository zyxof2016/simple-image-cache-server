# Vue接入示例

以下是一个完整的Vue示例，展示如何与图片缓存服务器进行交互。

## 1. 安装依赖

```bash
npm install axios
```

## 2. 创建图片缓存服务

创建 `src/services/imageCacheService.js`：

```javascript
import axios from 'axios';

// 创建axios实例
const imageCacheApi = axios.create({
  baseURL: process.env.VUE_APP_IMAGE_CACHE_SERVER || 'http://localhost:3001',
  timeout: 60000, // 60秒超时
});

// 请求拦截器：为每个请求添加认证头
imageCacheApi.interceptors.request.use(
  (config) => {
    const apiKey = localStorage.getItem('api_key') || process.env.VUE_APP_API_KEY || 'your_default_api_key';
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
        console.error('认证失败:', error.response.data?.error || '未提供有效的API密钥');
      } else if (error.response.status === 429) {
        console.error('请求过于频繁:', error.response.data?.error || '请稍后重试');
      } else {
        console.error('服务器错误:', error.response.data?.error || '请稍后重试');
      }
    } else if (error.request) {
      // 请求已发出但没有收到响应
      console.error('网络错误:', error.request);
      console.error('网络错误，请检查服务器连接');
    } else {
      // 其他错误
      console.error('请求错误:', error.message);
    }
    return Promise.reject(error);
  }
);

/**
 * 上传图片
 * @param {File} file 图片文件
 * @param {string} imageId 图片ID
 * @returns {Promise<Object>} 上传结果
 */
export async function uploadImage(file, imageId) {
  const formData = new FormData();
  formData.append('image', file);

  try {
    const response = await imageCacheApi.post(`/upload/${imageId}`, formData, {
      headers: {
        'Content-Type': 'multipart/form-data'
      }
    });
    return {
      success: true,
      id: response.data.id,
      message: response.data.message
    };
  } catch (error) {
    return {
      success: false,
      id: null,
      message: error.response?.data?.error || error.message
    };
  }
}

/**
 * 使用应用ID上传图片
 * @param {File} file 图片文件
 * @param {string} appId 应用ID
 * @param {string} imageId 图片ID
 * @returns {Promise<Object>} 上传结果
 */
export async function uploadImageWithApp(file, appId, imageId) {
  const formData = new FormData();
  formData.append('image', file);

  try {
    const response = await imageCacheApi.post(`/upload/${appId}/${imageId}`, formData, {
      headers: {
        'Content-Type': 'multipart/form-data'
      }
    });
    return {
      success: true,
      id: response.data.id,
      message: response.data.message
    };
  } catch (error) {
    return {
      success: false,
      id: null,
      message: error.response?.data?.error || error.message
    };
  }
}

/**
 * 获取图片Blob
 * @param {string} imageId 图片ID
 * @returns {Promise<Blob|null>} 图片Blob或null
 */
export async function getImageBlob(imageId) {
  try {
    const response = await imageCacheApi.get(`/image/${imageId}`, {
      responseType: 'blob'
    });
    return response.data;
  } catch (error) {
    console.error('获取图片失败:', error);
    return null;
  }
}

/**
 * 使用应用ID获取图片Blob
 * @param {string} appId 应用ID
 * @param {string} imageId 图片ID
 * @returns {Promise<Blob|null>} 图片Blob或null
 */
export async function getImageBlobWithApp(appId, imageId) {
  try {
    const response = await imageCacheApi.get(`/image/${appId}/${imageId}`, {
      responseType: 'blob'
    });
    return response.data;
  } catch (error) {
    console.error('获取图片失败:', error);
    return null;
  }
}

/**
 * 获取图片URL（用于img标签）
 * @param {string} imageId 图片ID
 * @returns {Promise<string|null>} 图片URL或null
 */
export async function getImageUrl(imageId) {
  const blob = await getImageBlob(imageId);
  if (blob) {
    return URL.createObjectURL(blob);
  }
  return null;
}

/**
 * 使用应用ID获取图片URL（用于img标签）
 * @param {string} appId 应用ID
 * @param {string} imageId 图片ID
 * @returns {Promise<string|null>} 图片URL或null
 */
export async function getImageUrlWithApp(appId, imageId) {
  const blob = await getImageBlobWithApp(appId, imageId);
  if (blob) {
    return URL.createObjectURL(blob);
  }
  return null;
}

/**
 * 清理图片URL（避免内存泄漏）
 * @param {string} url 图片URL
 */
export function revokeImageUrl(url) {
  if (url) {
    URL.revokeObjectURL(url);
  }
}

export default {
  uploadImage,
  uploadImageWithApp,
  getImageBlob,
  getImageBlobWithApp,
  getImageUrl,
  getImageUrlWithApp,
  revokeImageUrl
};
```

## 3. 创建可复用的Vue组件

创建 `src/components/ImageUploader.vue`：

```vue
<template>
  <div class="image-uploader">
    <div class="upload-area" @dragover.prevent="handleDragOver" @drop.prevent="handleDrop">
      <input 
        type="file" 
        ref="fileInput" 
        @change="handleFileSelect" 
        accept="image/*" 
        style="display: none;"
      >
      <button @click="$refs.fileInput.click()" class="upload-btn">选择文件</button>
      <p>或拖拽图片到此处</p>
      <div v-if="selectedFile" class="file-info">
        <p>已选择文件: {{ selectedFile.name }}</p>
        <p>文件大小: {{ formatFileSize(selectedFile.size) }}</p>
      </div>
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

    <div class="image-id-input">
      <input 
        v-model="imageId" 
        placeholder="输入图片ID以获取图片" 
        @keyup.enter="loadImage"
      >
      <button @click="loadImage" :disabled="!imageId || loadingImage">获取图片</button>
    </div>
  </div>
</template>

<script>
import { uploadImage, getImageUrl, revokeImageUrl } from '@/services/imageCacheService';

export default {
  name: 'ImageUploader',
  data() {
    return {
      selectedFile: null,
      uploading: false,
      uploadProgress: 0,
      uploadResult: null,
      imageId: '',
      loadingImage: false,
      imageSrc: null
    };
  },
  methods: {
    handleFileSelect(event) {
      const file = event.target.files[0];
      if (file && file.type.startsWith('image/')) {
        this.selectedFile = file;
      }
    },
    
    handleDragOver(event) {
      event.preventDefault();
    },
    
    handleDrop(event) {
      event.preventDefault();
      const file = event.dataTransfer.files[0];
      if (file && file.type.startsWith('image/')) {
        this.selectedFile = file;
      }
    },
    
    async uploadImage() {
      if (!this.selectedFile) {
        this.uploadResult = { success: false, message: '请选择图片文件' };
        return;
      }

      this.uploading = true;
      this.uploadProgress = 0;
      this.uploadResult = null;

      try {
        // 生成唯一的图片ID（这里简单使用时间戳，实际应用中可以使用UUID）
        const imageId = 'img_' + Date.now();
        
        const result = await uploadImage(this.selectedFile, imageId);
        this.uploadResult = result;
        
        if (result.success) {
          this.imageId = imageId; // 设置图片ID以便获取
        }
      } catch (error) {
        this.uploadResult = {
          success: false,
          message: error.message
        };
      } finally {
        this.uploading = false;
      }
    },
    
    async loadImage() {
      if (!this.imageId) return;
      
      this.loadingImage = true;
      
      try {
        // 发送事件通知父组件加载图片
        this.$emit('load-image', this.imageId);
      } catch (error) {
        console.error('加载图片失败:', error);
      } finally {
        this.loadingImage = false;
      }
    },
    
    formatFileSize(bytes) {
      if (bytes === 0) return '0 Bytes';
      const k = 1024;
      const sizes = ['Bytes', 'KB', 'MB', 'GB'];
      const i = Math.floor(Math.log(bytes) / Math.log(k));
      return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
    }
  }
};
</script>

<style scoped>
.image-uploader {
  border: 1px solid #ddd;
  border-radius: 8px;
  padding: 20px;
  margin: 20px 0;
}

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

.file-info {
  margin-top: 10px;
  padding: 10px;
  background-color: #f8f9fa;
  border-radius: 4px;
}

.file-info p {
  margin: 5px 0;
  font-size: 14px;
  color: #666;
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
  background-color: #d4edda;
  border: 1px solid #c3e6cb;
}

.error {
  color: #dc3545;
  background-color: #f8d7da;
  border: 1px solid #f5c6cb;
}

.image-id-input {
  display: flex;
  gap: 10px;
  margin-top: 20px;
}

.image-id-input input {
  flex: 1;
  padding: 8px;
  border: 1px solid #ddd;
  border-radius: 4px;
}

.image-id-input button {
  padding: 8px 16px;
  background-color: #28a745;
  color: white;
  border: none;
  border-radius: 4px;
  cursor: pointer;
}

.image-id-input button:disabled {
  background-color: #6c757d;
  cursor: not-allowed;
}
</style>
```

创建 `src/components/ImageViewer.vue`：

```vue
<template>
  <div class="image-viewer">
    <div v-if="loading" class="loading">
      <div class="spinner"></div>
      <p>加载中...</p>
    </div>
    
    <div v-else-if="error" class="error">
      <p>{{ error }}</p>
      <button @click="retry" v-if="imageId">重试</button>
    </div>
    
    <div v-else-if="imageSrc" class="image-container">
      <img 
        :src="imageSrc" 
        :alt="imageId || '图片'" 
        @load="onImageLoad" 
        @error="onImageError"
        class="image"
      />
      <div class="image-info">
        <p>图片ID: {{ imageId }}</p>
        <button @click="clearImage">清除图片</button>
      </div>
    </div>
    
    <div v-else class="no-image">
      <p>暂无图片显示</p>
    </div>
  </div>
</template>

<script>
import { getImageUrl, revokeImageUrl } from '@/services/imageCacheService';

export default {
  name: 'ImageViewer',
  props: {
    imageId: {
      type: String,
      default: null
    },
    appId: {
      type: String,
      default: null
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
      handler(newId) {
        if (newId) {
          this.loadImage();
        } else {
          this.clearImage();
        }
      },
      immediate: true
    }
  },
  methods: {
    async loadImage() {
      if (!this.imageId) {
        this.clearImage();
        return;
      }

      this.loading = true;
      this.error = null;
      
      // 清理之前的图片URL
      if (this.imageSrc) {
        revokeImageUrl(this.imageSrc);
        this.imageSrc = null;
      }

      try {
        let url;
        if (this.appId) {
          // 使用getImageUrlWithApp函数
          const blob = await this.getImageBlobWithApp(this.appId, this.imageId);
          if (blob) {
            url = URL.createObjectURL(blob);
          }
        } else {
          url = await getImageUrl(this.imageId);
        }
        
        if (url) {
          this.imageSrc = url;
        } else {
          this.error = '图片加载失败';
        }
      } catch (error) {
        this.error = error.message || '加载图片失败';
      } finally {
        this.loading = false;
      }
    },
    
    async getImageBlobWithApp(appId, imageId) {
      // 这里应该调用对应的service方法
      // 为简化示例，我们直接使用getImageUrl
      return await getImageUrl(imageId);
    },
    
    onImageLoad() {
      this.$emit('load', this.imageId);
    },
    
    onImageError() {
      this.error = '图片加载失败';
      this.$emit('error', this.imageId);
    },
    
    clearImage() {
      if (this.imageSrc) {
        revokeImageUrl(this.imageSrc);
        this.imageSrc = null;
      }
      this.loading = false;
      this.error = null;
      this.$emit('clear');
    },
    
    retry() {
      this.loadImage();
    }
  },
  beforeUnmount() {
    this.clearImage();
  }
};
</script>

<style scoped>
.image-viewer {
  border: 1px solid #ddd;
  border-radius: 8px;
  padding: 20px;
  margin: 20px 0;
  min-height: 200px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.loading {
  text-align: center;
}

.spinner {
  width: 40px;
  height: 40px;
  border: 4px solid #f3f3f3;
  border-top: 4px solid #007bff;
  border-radius: 50%;
  animation: spin 1s linear infinite;
  margin: 0 auto 10px;
}

@keyframes spin {
  0% { transform: rotate(0deg); }
  100% { transform: rotate(360deg); }
}

.error {
  text-align: center;
  color: #dc3545;
}

.error button {
  margin-top: 10px;
  padding: 8px 16px;
  background-color: #007bff;
  color: white;
  border: none;
  border-radius: 4px;
  cursor: pointer;
}

.image-container {
  text-align: center;
}

.image {
  max-width: 100%;
  max-height: 400px;
  border-radius: 8px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.1);
}

.image-info {
  margin-top: 10px;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.image-info button {
  padding: 6px 12px;
  background-color: #dc3545;
  color: white;
  border: none;
  border-radius: 4px;
  cursor: pointer;
}

.no-image {
  color: #6c757d;
  font-style: italic;
}
</style>
```

## 4. 在Vue应用中使用

创建 `src/views/ImageCacheDemo.vue`：

```vue
<template>
  <div class="image-cache-demo">
    <h1>图片缓存服务器Vue接入示例</h1>
    
    <div class="demo-section">
      <h2>图片上传</h2>
      <ImageUploader @load-image="handleLoadImage" />
    </div>
    
    <div class="demo-section">
      <h2>图片显示</h2>
      <ImageViewer :image-id="currentImageId" />
    </div>
    
    <div class="demo-section">
      <h2>直接在img标签中显示图片</h2>
      <div class="direct-image-example">
        <p>说明：由于路径中的应用ID仅用于认证和速率控制，上传和获取图片时无论使用哪个应用ID，只要图片ID相同，就会指向同一个文件。</p>
        
        <div class="image-examples">
          <div class="image-example">
            <h3>不带应用ID的路径</h3>
            <input v-model="exampleImageId" placeholder="输入图片ID" />
            <img 
              v-if="exampleImageId" 
              :src="`${serverUrl}/image/${exampleImageId}`" 
              :alt="`Image ${exampleImageId}`"
              @error="handleDirectImageError"
              class="example-image"
            />
          </div>
          
          <div class="image-example">
            <h3>带应用ID的路径</h3>
            <div class="input-group">
              <input v-model="exampleAppId" placeholder="应用ID" />
              <input v-model="exampleImageId" placeholder="图片ID" />
            </div>
            <img 
              v-if="exampleAppId && exampleImageId" 
              :src="`${serverUrl}/image/${exampleAppId}/${exampleImageId}`" 
              :alt="`Image ${exampleImageId}`"
              @error="handleDirectImageError"
              class="example-image"
            />
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import ImageUploader from '@/components/ImageUploader.vue';
import ImageViewer from '@/components/ImageViewer.vue';

export default {
  name: 'ImageCacheDemo',
  components: {
    ImageUploader,
    ImageViewer
  },
  data() {
    return {
      currentImageId: null,
      exampleImageId: '',
      exampleAppId: 'default',
      serverUrl: process.env.VUE_APP_IMAGE_CACHE_SERVER || 'http://localhost:3001'
    };
  },
  methods: {
    handleLoadImage(imageId) {
      this.currentImageId = imageId;
    },
    
    handleDirectImageError(event) {
      console.error('直接图片加载失败:', event.target.src);
      event.target.style.display = 'none';
    }
  }
};
</script>

<style scoped>
.image-cache-demo {
  max-width: 1200px;
  margin: 0 auto;
  padding: 20px;
}

.demo-section {
  margin-bottom: 40px;
}

.demo-section h2 {
  border-bottom: 2px solid #007bff;
  padding-bottom: 10px;
  margin-bottom: 20px;
}

.direct-image-example {
  background-color: #f8f9fa;
  padding: 20px;
  border-radius: 8px;
}

.direct-image-example p {
  margin-bottom: 20px;
  line-height: 1.6;
}

.image-examples {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 30px;
}

.image-example {
  background-color: white;
  padding: 20px;
  border-radius: 8px;
  box-shadow: 0 2px 8px rgba(0,0,0,0.1);
}

.image-example h3 {
  margin-top: 0;
  margin-bottom: 15px;
  color: #333;
}

.input-group {
  display: flex;
  gap: 10px;
  margin-bottom: 15px;
}

.input-group input {
  flex: 1;
  padding: 8px;
  border: 1px solid #ddd;
  border-radius: 4px;
}

.image-example input {
  width: 100%;
  padding: 8px;
  margin-bottom: 15px;
  border: 1px solid #ddd;
  border-radius: 4px;
}

.example-image {
  max-width: 100%;
  max-height: 200px;
  border-radius: 4px;
  box-shadow: 0 1px 4px rgba(0,0,0,0.1);
}
</style>
```

## 5. 环境变量配置

创建 `.env` 文件：

```env
# 图片缓存服务器地址
VUE_APP_IMAGE_CACHE_SERVER=http://localhost:3001

# API密钥（开发环境）
VUE_APP_API_KEY=YOUR_API_KEY_HERE
```

## 6. 路由配置

在 `src/router/index.js` 中添加路由：

```javascript
import { createRouter, createWebHistory } from 'vue-router';
import ImageCacheDemo from '@/views/ImageCacheDemo.vue';

const routes = [
  {
    path: '/',
    name: 'Home',
    component: () => import('@/views/Home.vue')
  },
  {
    path: '/image-cache-demo',
    name: 'ImageCacheDemo',
    component: ImageCacheDemo
  }
];

const router = createRouter({
  history: createWebHistory(process.env.BASE_URL),
  routes
});

export default router;
```

## 7. 使用说明

1. 安装依赖：
```bash
npm install axios
```

2. 将上述代码保存到相应的Vue文件中

3. 配置环境变量：
   - 修改 `.env` 文件中的 `VUE_APP_API_KEY` 为你的实际API密钥

4. 运行Vue应用：
```bash
npm run serve
```

5. 访问 `http://localhost:8080/image-cache-demo` 查看示例

## 8. 重要说明

由于路径中的应用ID仅用于认证和速率控制，上传和获取图片时无论使用哪个应用ID，只要图片ID相同，就会指向同一个文件。这意味着：

1. 通过 `/upload/app1/image1` 和 `/upload/app2/image1` 上传的文件会覆盖彼此
2. 通过 `/image/app1/image1` 和 `/image/app2/image1` 获取的是同一个文件
3. 这种设计简化了文件管理，但需要注意文件ID的唯一性