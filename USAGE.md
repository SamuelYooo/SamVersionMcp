# Sam Version MCP 使用文档

Sam Version MCP 是一个本地 MCP Server，用于让不支持多模态的模型通过工具调用间接识别图片。GLM-5.2、DeepSeek V4 Pro 等模型可以通过 MCP 调用本服务，本服务再把图片转成视觉模型 API 可识别的请求格式，并返回图片理解结果。

## 功能概览

- 支持从本地图片路径识别图片内容
- 支持从 Base64 图片数据识别图片内容
- 支持 OpenAI 兼容视觉接口
- 支持简单 JSON Body 自定义接口
- 支持通过配置文件、环境变量、命令行参数配置 `api_url` 和 `model_id`

## 配置文件

复制示例配置：

```powershell
Copy-Item config.example.json config.json
```

修改 `config.json`：

```json
{
  "server_name": "sam-version-mcp",
  "server_version": "0.0.1",
  "image_upload_dir": "uploads",
  "max_image_bytes": 20971520,
  "vision": {
    "api_url": "https://api.example.com/v1/chat/completions",
    "api_key": "sk-your-api-key-here",
    "model_id": "gpt-4o",
    "api_format": "openai",
    "timeout_seconds": 120,
    "default_prompt": "请描述这张图片的内容"
  }
}
```

### 字段说明

| 字段 | 说明 |
| --- | --- |
| `vision.api_url` | 视觉模型 API 地址，例如 OpenAI 兼容的 `/v1/chat/completions` |
| `vision.api_key` | 视觉模型 API Key |
| `vision.model_id` | 视觉模型 ID，例如 `gpt-4o`、`qwen-vl-plus`、`glm-4v` |
| `vision.api_format` | 请求格式，可选 `openai` 或 `json_body` |
| `vision.timeout_seconds` | HTTP 请求超时时间 |
| `vision.default_prompt` | 未传 prompt 时使用的默认识别提示词 |

## 环境变量

环境变量优先级高于配置文件。

| 环境变量 | 说明 |
| --- | --- |
| `VISION_API_URL` | 覆盖 `vision.api_url` |
| `VISION_API_KEY` | 覆盖 `vision.api_key` |
| `VISION_MODEL_ID` | 覆盖 `vision.model_id` |
| `VISION_API_FORMAT` | 覆盖 `vision.api_format`，可选 `openai`、`json`、`json_body` |
| `VISION_DEFAULT_PROMPT` | 覆盖默认提示词 |

PowerShell 示例：

```powershell
$env:VISION_API_URL="https://api.example.com/v1/chat/completions"
$env:VISION_API_KEY="sk-your-api-key-here"
$env:VISION_MODEL_ID="gpt-4o"
$env:VISION_API_FORMAT="openai"
```

## 命令行启动

使用配置文件启动：

```powershell
cargo run -- --config config.json
```

使用命令行参数覆盖配置：

```powershell
cargo run -- --config config.json --api-url "https://api.example.com/v1/chat/completions" --model-id "gpt-4o" --api-key "sk-your-api-key-here"
```

编译 release 版本：

```powershell
cargo build --release
```

编译后直接运行：

```powershell
.\target\release\sam-version-mcp.exe --config config.json
```

## MCP 客户端配置

### TRAE / Claude Desktop 配置示例

```json
{
  "mcpServers": {
    "vision": {
      "command": "E:/mywork/samVersionMCP/target/release/sam-version-mcp.exe",
      "args": ["--config", "E:/mywork/samVersionMCP/config.json"],
      "env": {
        "VISION_API_URL": "https://api.example.com/v1/chat/completions",
        "VISION_API_KEY": "sk-your-api-key-here",
        "VISION_MODEL_ID": "gpt-4o",
        "VISION_API_FORMAT": "openai"
      }
    }
  }
}
```

如果你不想在 MCP 配置里写 API Key，可以只在系统环境变量里设置 `VISION_API_KEY`。

## MCP Tools

### `vision_recognize`

从本地图片路径识别图片。

参数：

| 参数 | 必填 | 说明 |
| --- | --- | --- |
| `image_path` | 是 | 本地图片路径 |
| `prompt` | 否 | 图片识别提示词 |
| `api_url` | 否 | 临时覆盖默认 API URL |
| `api_key` | 否 | 临时覆盖默认 API Key |

示例调用参数：

```json
{
  "image_path": "E:/images/test.png",
  "prompt": "请识别这张图中的文字，并描述主要内容"
}
```

### `vision_recognize_base64`

从 Base64 图片数据识别图片。

参数：

| 参数 | 必填 | 说明 |
| --- | --- | --- |
| `image_base64` | 是 | Base64 编码图片，可以带 `data:image/png;base64,` 前缀 |
| `mime_type` | 否 | 图片 MIME 类型，例如 `image/png`、`image/jpeg` |
| `prompt` | 否 | 图片识别提示词 |
| `api_url` | 否 | 临时覆盖默认 API URL |
| `api_key` | 否 | 临时覆盖默认 API Key |

示例调用参数：

```json
{
  "image_base64": "data:image/png;base64,iVBORw0KGgoAAAANSUhEUg...",
  "mime_type": "image/png",
  "prompt": "请描述图片内容"
}
```

### `vision_config`

查看当前视觉模型配置，不会返回 API Key 明文，只返回是否已配置 API Key。

## API 格式

### OpenAI 兼容格式

当 `api_format` 为 `openai` 时，请求体格式如下：

```json
{
  "model": "gpt-4o",
  "messages": [
    {
      "role": "user",
      "content": [
        {
          "type": "text",
          "text": "请描述这张图片的内容"
        },
        {
          "type": "image_url",
          "image_url": {
            "url": "data:image/png;base64,..."
          }
        }
      ]
    }
  ],
  "max_tokens": 4096
}
```

### JSON Body 自定义格式

当 `api_format` 为 `json_body` 或环境变量 `VISION_API_FORMAT=json` 时，请求体格式如下：

```json
{
  "model_id": "your-model-id",
  "image": "base64...",
  "mime_type": "image/png",
  "prompt": "请描述这张图片的内容"
}
```

服务会优先从响应中的 `text`、`content`、`result` 字段提取结果。如果都不存在，则返回完整 JSON。

## 使用建议

- 对 GLM-5.2、DeepSeek V4 Pro 这类非多模态模型，提示词里可以直接要求它调用 `vision_recognize` 工具读取图片内容。
- 如果图片在本机磁盘，优先使用 `vision_recognize`。
- 如果图片来自网页、剪贴板或外部系统，优先转成 Base64 后使用 `vision_recognize_base64`。
- 不建议把 `api_key` 写入日志、公开仓库或共享文档。

## 常见问题

### 1. 为什么模型本身不能看图，但可以识别图片？

模型本身不直接识别图片，而是通过 MCP Tool 调用本服务。本服务把图片发送给真正支持视觉能力的模型 API，然后把识别结果以文本返回给 GLM-5.2 或 DeepSeek V4 Pro。

### 2. `api_url` 和 `model_id` 有什么区别？

`api_url` 是 HTTP 接口地址，通常是服务商的请求 endpoint。`model_id` 是请求体里的模型标识，用来告诉服务商调用哪个视觉模型。

### 3. OpenAI 兼容接口一定能用吗？

只要你的视觉服务支持 OpenAI Chat Completions 的图片输入格式，一般就能用。如果服务商字段不同，请使用 `json_body`，或者按你的服务商协议扩展 `vision.rs`。

### 4. 图片大小限制是多少？

当前默认最大 20MB。超过限制会返回参数错误。

