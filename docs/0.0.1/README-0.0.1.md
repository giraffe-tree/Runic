# Runic MVP 技术方案 v0.0.1

## 1. 概述

Runic 是一个 Rust 实现的 Code Agent，通过对接 LLM  API 和工具调用，辅助用户完成编程任务。

**MVP 目标**：实现一个可运行的命令行工具，支持单轮对话、基础工具调用和文件操作。

## 2. MVP 范围

### 2.1 包含功能

| 功能 | 说明 |
|------|------|
| 单模型支持 | 优先支持 OpenAI API (兼容格式) |
| 基础工具 | 文件读取、文件写入、命令执行 |
| 命令行交互 | 简单的 REPL 模式 |
| 配置加载 | 从环境变量或配置文件读取 API 密钥 |

### 2.2 不包含功能

- 多模型提供商支持
- MCP 协议集成
- 检查点/回滚机制
- 并行工具调用
- 流式响应
- 复杂的终端 UI

## 3. 架构设计

```
┌─────────┐     ┌─────────────┐     ┌─────────────┐     ┌──────────┐
│   CLI   │────▶│  Core Agent │────▶│    Tools    │────▶│  LLM API │
└─────────┘     └─────────────┘     └─────────────┘     └──────────┘
                      │
                      ▼
                ┌─────────────┐
                │   Session   │
                └─────────────┘
```

### 模块职责

- **CLI**: 参数解析、启动入口
- **Core Agent**: 主循环，协调 LLM 调用和工具执行
- **Session**: 维护对话历史
- **Tools**: 工具注册与执行
- **Model**: HTTP 客户端，对接 OpenAI API

## 4. 数据结构

### 4.1 核心类型

```rust
// 消息
struct Message {
    role: Role,  // System / User / Assistant / Tool
    content: String,
}

// 工具定义
struct Tool {
    name: String,
    description: String,
    parameters: serde_json::Value,  // JSON Schema
}

// 工具调用请求
struct ToolCall {
    id: String,
    name: String,
    arguments: serde_json::Value,
}

// 工具执行结果
struct ToolResult {
    tool_call_id: String,
    output: String,
    is_error: bool,
}
```

### 4.2 API 请求/响应

```rust
// 兼容 OpenAI Chat Completions API
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    tools: Option<Vec<Tool>>,
}

struct ChatResponse {
    message: Message,
    tool_calls: Vec<ToolCall>,
}
```

## 5. 接口设计

### 5.1 Tool Trait

```rust
#[async_trait]
trait ToolHandler: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> Value;
    async fn execute(&self, args: Value) -> Result<String>;
}
```

### 5.2 Model Provider Trait

```rust
#[async_trait]
trait ModelProvider: Send + Sync {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse>;
}
```

## 6. 工具列表

### 6.1 read_file

```json
{
  "name": "read_file",
  "description": "读取指定文件的内容",
  "parameters": {
    "type": "object",
    "properties": {
      "path": {
        "type": "string",
        "description": "文件路径"
      }
    },
    "required": ["path"]
  }
}
```

### 6.2 write_file

```json
{
  "name": "write_file",
  "description": "写入内容到指定文件",
  "parameters": {
    "type": "object",
    "properties": {
      "path": {
        "type": "string",
        "description": "文件路径"
      },
      "content": {
        "type": "string",
        "description": "文件内容"
      }
    },
    "required": ["path", "content"]
  }
}
```

### 6.3 execute_command

```json
{
  "name": "execute_command",
  "description": "执行 shell 命令",
  "parameters": {
    "type": "object",
    "properties": {
      "command": {
        "type": "string",
        "description": "要执行的命令"
      },
      "working_dir": {
        "type": "string",
        "description": "工作目录（可选）"
      }
    },
    "required": ["command"]
  }
}
```

## 7. 配置

### 7.1 环境变量

```bash
export RUNIC_API_KEY="sk-..."
export RUNIC_MODEL="gpt-4o-mini"
export RUNIC_BASE_URL="https://api.openai.com/v1"  # 可选，用于兼容其他服务
```

### 7.2 配置文件

路径: `~/.runic/config.toml`

```toml
[model]
api_key = "sk-..."
model = "gpt-4o-mini"
base_url = "https://api.openai.com/v1"
```

## 8. 开发计划

### Phase 1: 基础框架
- [ ] 项目初始化 (Cargo.toml)
- [ ] 基础类型定义
- [ ] HTTP 客户端封装

### Phase 2: 核心功能
- [ ] OpenAI API 对接
- [ ] 工具系统框架
- [ ] 三个基础工具实现

### Phase 3: 交互层
- [ ] 命令行参数解析
- [ ] REPL 模式
- [ ] 配置文件加载

### Phase 4: 测试优化
- [ ] 单元测试
- [ ] 集成测试
- [ ] 错误处理完善

## 9. 目录结构

```
runic/
├── Cargo.toml
├── src/
│   ├── main.rs          # 入口
│   ├── cli.rs           # 命令行解析
│   ├── agent.rs         # 核心 Agent 逻辑
│   ├── session.rs       # 会话管理
│   ├── model/
│   │   ├── mod.rs
│   │   ├── provider.rs  # ModelProvider trait
│   │   └── openai.rs    # OpenAI 实现
│   └── tools/
│       ├── mod.rs
│       ├── registry.rs  # 工具注册表
│       ├── read_file.rs
│       ├── write_file.rs
│       └── execute_command.rs
└── docs/
    └── 0.0.1/
        └── README.md    # 本文档
```

## 10. 使用示例

```bash
# 构建
cargo build --release

# 设置密钥
export RUNIC_API_KEY="sk-..."

# 启动 REPL
./target/release/runic

# 单条命令模式
./target/release/runic -c "读取 src/main.rs 并解释其功能"
```

---

**下一步**: 进入 Phase 1 开发，创建项目基础框架。
