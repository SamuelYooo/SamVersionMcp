# Rust 视觉模型 MCP 服务器 — 实施计划

## 一、架构概览

```
┌─────────────┐   stdio/SSE    ┌──────────────────┐   HTTP/REST   ┌──────────────────┐
│  MCP Client │ ◄────────────► │  Rust MCP Server │ ◄────────────►│  视觉模型 API    │
│  (TRAE等)    │   JSON-RPC     │  (rmcp SDK)      │   multipart   │  (自定义URL)      │
└─────────────┘                └──────────────────┘               └──────────────────┘
                                       │
                                  ┌────┴────┐
                                  │ 本地存储 │
                                  │ uploads/│
                                  └─────────┘
```

## 二、技术选型

| 组件 | 选型 | 理由 |
|------|------|------|
| MCP SDK | `rmcp` (官方 Rust MCP SDK) | 官方维护，类型安全，支持 stdio/SSE transport |
| HTTP 客户端 | `reqwest` | Rust 生态最成熟的 HTTP 客户端 |
| 序列化 | `serde` + `serde_json` | MCP 协议基于 JSON-RPC |
| 异步运行时 | `tokio` | rmcp 和 reqwest 的共同依赖 |
| 图片处理 | `base64` 编码 | 将图片编码为 base64 发送到视觉 API |
| CLI | `clap` | 配置端口、模型 URL 等参数 |
| 日志 | `tracing` | 结构化日志 |

## 三、项目结构

```
sam-version-mcp/
├── Cargo.toml
├── config.example.json          # 示例配置
├── src/
│   ├── main.rs                  # 入口：CLI 参数解析 + 服务器启动
│   ├── config.rs                # 配置结构体与加载逻辑
│   ├── server.rs                # MCP Server 实现（Tool 定义 + 路由）
│   ├── vision.rs                # 视觉模型 HTTP 调用封装
│   ├── image.rs                 # 图片读取、验证、base64 编码
│   └── error.rs                 # 统一错误类型
└── README.md
```

## 四、MCP 工具设计（Tools）

### Tool 1: `vision_recognize`
**功能**：识别单张图片内容

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `image_path` | string | ✅ | 本地图片路径 |
| `prompt` | string | ❌ | 识别提示词，默认 "请描述这张图片的内容" |
| `api_url` | string | ❌ | 覆盖默认的视觉模型 URL |
| `api_key` | string | ❌ | 覆盖默认的 API Key |

**返回**：JSON 格式的识别结果文本

### Tool 2: `vision_recognize_base64`
**功能**：通过 base64 编码的图片数据进行识别

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `image_base64` | string | ✅ | Base64 编码的图片数据 |
| `mime_type` | string | ❌ | MIME 类型，默认 image/png |
| `prompt` | string | ❌ | 识别提示词 |

**返回**：JSON 格式的识别结果文本

### Tool 3: `vision_list_models`
**功能**：列出当前配置的视觉模型信息

无参数，返回当前使用的 URL、模型名、是否需要认证等信息。

## 五、视觉模型调用策略

服务器支持两种 API 格式，通过配置中的 `api_format` 字段切换：

### 格式 A — OpenAI 兼容格式（默认）

```json
POST {api_url}
{
  "model": "gpt-4-vision-preview",
  "messages": [{
    "role": "user",
    "content": [
      {"type": "text", "text": "描述这张图片"},
      {"type": "image_url", "image_url": {"url": "data:image/png;base64,..."}}
    ]
  }]
}
```

### 格式 B — 自定义表单格式

```json
POST {api_url}
Content-Type: multipart/form-data
- image: <binary>
- prompt: "描述这张图片"
```

### 格式 C — 纯 JSON body

```json
POST {api_url}
{
  "image": "base64...",
  "prompt": "描述这张图片"
}
```

## 六、配置文件设计（config.example.json）

```json
{
  "server": {
    "name": "sam-version-mcp",
    "version": "0.0.1"
  },
  "transport": {
    "type": "stdio"
  },
  "vision": {
    "api_url": "https://api.example.com/v1/chat/completions",
    "api_key": "sk-xxx",
    "model_id": "gpt-4-vision-preview",
    "api_format": "openai",
    "timeout_seconds": 60,
    "max_image_size_mb": 20,
    "default_prompt": "请描述这张图片的内容"
  },
  "upload_dir": "./uploads"
}
```

## 七、核心流程

```
1. 用户/Client 调用 vision_recognize tool
        │
        ▼
2. 读取本地图片文件 → 验证格式/大小
        │
        ▼
3. Base64 编码图片数据
        │
        ▼
4. 构建 HTTP 请求（根据 api_format 组装 payload）
        │
        ▼
5. 发送到 api_url，携带 API Key（如有）
        │
        ▼
6. 解析响应 → 提取识别文本
        │
        ▼
7. 返回 MCP Tool 结果给 Client
```

## 八、实现步骤清单

| 步骤 | 内容 | 优先级 |
|------|------|--------|
| 1 | 初始化 Cargo 项目，添加 rmcp + tokio + reqwest 等依赖 | P0 |
| 2 | 实现 `config.rs` — 配置结构体、加载、CLI 参数 | P0 |
| 3 | 实现 `error.rs` — 统一错误类型，MCP error code 映射 | P0 |
| 4 | 实现 `image.rs` — 图片读取、格式验证、base64 编码 | P0 |
| 5 | 实现 `vision.rs` — HTTP 客户端封装，支持三种 API 格式 | P0 |
| 6 | 实现 `server.rs` — MCP Server 核心，注册 3 个 Tools | P0 |
| 7 | 实现 `main.rs` — 入口函数，CLI 解析，服务启动 | P0 |
| 8 | 编译验证 + 修复类型错误 | P0 |
| 9 | 创建 `config.example.json` 和 README | P1 |

## 九、关键设计决策

1. **Transport 选择**：默认使用 **stdio** 模式（本地 MCP 标准），同时支持可选的 **SSE** 模式（HTTP 远程访问）
2. **图片不持久存储**：默认不在本地保存上传的图片副本，直接编码后发送；如需要可通过配置开启
3. **API Key 安全**：通过环境变量 `VISION_API_KEY` 或配置文件传入，绝不写入日志
4. **超时与重试**：HTTP 请求默认 60s 超时，支持配置；暂不做自动重试（视觉调用通常昂贵）

---

## 十、配置说明

### 环境变量（优先级高于配置文件）

| 变量名 | 说明 |
|--------|------|
| `VISION_api_url` | 视觉模型 API URL |
| `VISION_API_KEY` | API Key |
| `VISION_model_id` | 模型名称 |
| `VISION_API_FORMAT` | API 格式：openai/form/json |
| `VISION_DEFAULT_PROMPT` | 默认提示词 |

### MCP 客户端配置示例

#### TRAE 配置

```json
{
  "mcpServers": {
    "vision": {
      "command": "sam-version-mcp",
      "args": ["--config", "config.json"],
      "env": {
        "VISION_API_KEY": "sk-xxx"
      }
    }
  }
}
```

#### Claude Desktop 配置

```json
{
  "mcpServers": {
    "vision": {
      "command": "sam-version-mcp",
      "args": ["--config", "config.json"]
    }
  }
}
```


