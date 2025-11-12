# Java接入示例

以下是一个简单的Java示例，展示如何与图片缓存服务器进行交互。

## 1. Maven依赖

```xml
<dependencies>
    <dependency>
        <groupId>org.apache.httpcomponents.client5</groupId>
        <artifactId>httpclient5</artifactId>
        <version>5.2.1</version>
    </dependency>
    <dependency>
        <groupId>com.fasterxml.jackson.core</groupId>
        <artifactId>jackson-databind</artifactId>
        <version>2.15.2</version>
    </dependency>
</dependencies>
```

## 2. Java代码示例

创建 `ImageCacheClient.java`：

```java
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import org.apache.hc.client5.http.classic.methods.HttpGet;
import org.apache.hc.client5.http.classic.methods.HttpPost;
import org.apache.hc.client5.http.entity.mime.MultipartEntityBuilder;
import org.apache.hc.client5.http.impl.classic.CloseableHttpClient;
import org.apache.hc.client5.http.impl.classic.CloseableHttpResponse;
import org.apache.hc.client5.http.impl.classic.HttpClients;
import org.apache.hc.core5.http.ContentType;
import org.apache.hc.core5.http.HttpEntity;
import org.apache.hc.core5.http.io.entity.EntityUtils;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;

public class ImageCacheClient {
    
    private final String serverUrl;
    private final String apiKey;
    private final ObjectMapper objectMapper;
    private final CloseableHttpClient httpClient;
    
    public ImageCacheClient(String serverUrl, String apiKey) {
        this.serverUrl = serverUrl;
        this.apiKey = apiKey;
        this.objectMapper = new ObjectMapper();
        this.httpClient = HttpClients.createDefault();
    }
    
    /**
     * 上传图片
     * @param imageFile 要上传的图片文件
     * @param imageId 图片ID
     * @return 上传结果
     * @throws IOException
     */
    public UploadResult uploadImage(File imageFile, String imageId) throws IOException {
        HttpPost post = new HttpPost(serverUrl + "/upload/" + imageId);
        post.setHeader("Authorization", "Bearer " + apiKey);
        
        MultipartEntityBuilder builder = MultipartEntityBuilder.create();
        builder.addBinaryBody("image", imageFile, ContentType.IMAGE_JPEG, imageFile.getName());
        HttpEntity entity = builder.build();
        post.setEntity(entity);
        
        try (CloseableHttpResponse response = httpClient.execute(post)) {
            String responseString = EntityUtils.toString(response.getEntity(), StandardCharsets.UTF_8);
            
            if (response.getCode() == 200) {
                JsonNode jsonNode = objectMapper.readTree(responseString);
                String id = jsonNode.get("id").asText();
                String message = jsonNode.get("message").asText();
                return new UploadResult(true, id, message, null);
            } else {
                return new UploadResult(false, null, "Upload failed", responseString);
            }
        }
    }
    
    /**
     * 使用应用ID上传图片
     * @param imageFile 要上传的图片文件
     * @param appId 应用ID
     * @param imageId 图片ID
     * @return 上传结果
     * @throws IOException
     */
    public UploadResult uploadImageWithApp(File imageFile, String appId, String imageId) throws IOException {
        HttpPost post = new HttpPost(serverUrl + "/upload/" + appId + "/" + imageId);
        post.setHeader("Authorization", "Bearer " + apiKey);
        
        MultipartEntityBuilder builder = MultipartEntityBuilder.create();
        builder.addBinaryBody("image", imageFile, ContentType.IMAGE_JPEG, imageFile.getName());
        HttpEntity entity = builder.build();
        post.setEntity(entity);
        
        try (CloseableHttpResponse response = httpClient.execute(post)) {
            String responseString = EntityUtils.toString(response.getEntity(), StandardCharsets.UTF_8);
            
            if (response.getCode() == 200) {
                JsonNode jsonNode = objectMapper.readTree(responseString);
                String id = jsonNode.get("id").asText();
                String message = jsonNode.get("message").asText();
                return new UploadResult(true, id, message, null);
            } else {
                return new UploadResult(false, null, "Upload failed", responseString);
            }
        }
    }
    
    /**
     * 获取图片
     * @param imageId 图片ID
     * @param outputPath 输出文件路径
     * @return 获取结果
     * @throws IOException
     */
    public boolean getImage(String imageId, String outputPath) throws IOException {
        HttpGet get = new HttpGet(serverUrl + "/image/" + imageId);
        get.setHeader("Authorization", "Bearer " + apiKey);
        
        try (CloseableHttpResponse response = httpClient.execute(get)) {
            if (response.getCode() == 200) {
                HttpEntity entity = response.getEntity();
                try (FileOutputStream out = new FileOutputStream(outputPath)) {
                    entity.writeTo(out);
                }
                EntityUtils.consume(entity);
                return true;
            } else {
                System.out.println("Failed to get image: " + response.getCode());
                return false;
            }
        }
    }
    
    /**
     * 使用应用ID获取图片
     * @param appId 应用ID
     * @param imageId 图片ID
     * @param outputPath 输出文件路径
     * @return 获取结果
     * @throws IOException
     */
    public boolean getImageWithApp(String appId, String imageId, String outputPath) throws IOException {
        HttpGet get = new HttpGet(serverUrl + "/image/" + appId + "/" + imageId);
        get.setHeader("Authorization", "Bearer " + apiKey);
        
        try (CloseableHttpResponse response = httpClient.execute(get)) {
            if (response.getCode() == 200) {
                HttpEntity entity = response.getEntity();
                try (FileOutputStream out = new FileOutputStream(outputPath)) {
                    entity.writeTo(out);
                }
                EntityUtils.consume(entity);
                return true;
            } else {
                System.out.println("Failed to get image: " + response.getCode());
                return false;
            }
        }
    }
    
    /**
     * 获取图片（返回字节数组）
     * @param imageId 图片ID
     * @return 图片字节数组，如果失败返回null
     * @throws IOException
     */
    public byte[] getImageBytes(String imageId) throws IOException {
        HttpGet get = new HttpGet(serverUrl + "/image/" + imageId);
        get.setHeader("Authorization", "Bearer " + apiKey);
        
        try (CloseableHttpResponse response = httpClient.execute(get)) {
            if (response.getCode() == 200) {
                HttpEntity entity = response.getEntity();
                byte[] imageBytes = EntityUtils.toByteArray(entity);
                EntityUtils.consume(entity);
                return imageBytes;
            } else {
                System.out.println("Failed to get image: " + response.getCode());
                return null;
            }
        }
    }
    
    public void close() throws IOException {
        httpClient.close();
    }
    
    // 结果类
    public static class UploadResult {
        public final boolean success;
        public final String id;
        public final String message;
        public final String error;
        
        public UploadResult(boolean success, String id, String message, String error) {
            this.success = success;
            this.id = id;
            this.message = message;
            this.error = error;
        }
    }
}
```

## 3. 使用示例

创建 `Example.java`：

```java
import java.io.File;
import java.io.IOException;

public class Example {
    public static void main(String[] args) {
        // 初始化客户端
        String serverUrl = "http://localhost:3001";
        String apiKey = "YOUR_API_KEY_HERE";  // 使用你的API密钥
        
        try (ImageCacheClient client = new ImageCacheClient(serverUrl, apiKey)) {
            
            // 上传图片
            File imageFile = new File("path/to/your/image.jpg");
            if (imageFile.exists()) {
                ImageCacheClient.UploadResult result = client.uploadImage(imageFile, "my-image-id");
                if (result.success) {
                    System.out.println("上传成功! 图片ID: " + result.id);
                } else {
                    System.out.println("上传失败: " + result.message);
                }
            } else {
                System.out.println("图片文件不存在: " + imageFile.getAbsolutePath());
            }
            
            // 使用应用ID上传图片
            if (imageFile.exists()) {
                ImageCacheClient.UploadResult result = client.uploadImageWithApp(imageFile, "default", "app-image-id");
                if (result.success) {
                    System.out.println("使用应用ID上传成功! 图片ID: " + result.id);
                } else {
                    System.out.println("使用应用ID上传失败: " + result.message);
                }
            }
            
            // 获取图片
            boolean getImageResult = client.getImage("my-image-id", "downloaded_image.jpg");
            if (getImageResult) {
                System.out.println("图片获取成功!");
            } else {
                System.out.println("图片获取失败!");
            }
            
            // 使用应用ID获取图片
            boolean getAppImageResult = client.getImageWithApp("default", "app-image-id", "downloaded_app_image.jpg");
            if (getAppImageResult) {
                System.out.println("使用应用ID获取图片成功!");
            } else {
                System.out.println("使用应用ID获取图片失败!");
            }
            
            // 获取图片为字节数组
            byte[] imageBytes = client.getImageBytes("my-image-id");
            if (imageBytes != null) {
                System.out.println("获取图片字节数组成功! 大小: " + imageBytes.length + " bytes");
            } else {
                System.out.println("获取图片字节数组失败!");
            }
            
        } catch (IOException e) {
            e.printStackTrace();
        }
    }
}
```

## 4. 完整的Maven项目结构

创建 `pom.xml`：

```xml
<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0"
         xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 http://maven.apache.org/xsd/maven-4.0.0.xsd">
    <modelVersion>4.0.0</modelVersion>

    <groupId>com.example</groupId>
    <artifactId>image-cache-client</artifactId>
    <version>1.0.0</version>
    <packaging>jar</packaging>

    <properties>
        <maven.compiler.source>11</maven.compiler.source>
        <maven.compiler.target>11</maven.compiler.target>
        <project.build.sourceEncoding>UTF-8</project.build.sourceEncoding>
    </properties>

    <dependencies>
        <dependency>
            <groupId>org.apache.httpcomponents.client5</groupId>
            <artifactId>httpclient5</artifactId>
            <version>5.2.1</version>
        </dependency>
        <dependency>
            <groupId>com.fasterxml.jackson.core</groupId>
            <artifactId>jackson-databind</artifactId>
            <version>2.15.2</version>
        </dependency>
    </dependencies>

    <build>
        <plugins>
            <plugin>
                <groupId>org.apache.maven.plugins</groupId>
                <artifactId>maven-compiler-plugin</artifactId>
                <version>3.11.0</version>
                <configuration>
                    <source>11</source>
                    <target>11</target>
                </configuration>
            </plugin>
        </plugins>
    </build>
</project>
```

## 5. 使用说明

1. 将上述代码保存到相应的Java文件中
2. 确保已安装Maven并配置好依赖
3. 修改 `serverUrl` 和 `apiKey` 为你的实际值
4. 运行示例代码

**重要提示**: 由于路径中的应用ID仅用于认证和速率控制，上传和获取图片时无论使用哪个应用ID，只要图片ID相同，就会指向同一个文件。