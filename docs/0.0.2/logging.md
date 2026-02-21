# Runic 日志系统设计

## 概述

Runic 采用事件驱动的结构化日志系统，基于 `tracing` 框架实现。设计目标是：

- **开发调试**: 完整的 Agent 循环追踪，快速定位问题
- **生产可观测**: 结构化日志支持分析和监控
- **低开销**: 零成本抽象，禁用级别无运行时开销

## 核心概念

### 日志 = 事件 + 维度标签

每条日志是一个结构化事件，包含以下维度：

```json
{
  "timestamp": "2024-01-01T00:00:00Z",
  "level": "INFO",
  "target": "runic::agent",
  "event": "tool_call",
  "session_id": "abc123",
  "turn": 3,
  "tool_name": "read_file",
  "duration_ms": 150,
  "message": "executed successfully"
}
```

### Level vs Event Type

| 维度 | 作用 | 控制 |
|------|------|------|
| **Level** | 重要性过滤 | 这行日志**是否输出** |
| **Event Type** | 业务语义 | 这行日志**代表什么** |

```rust
// 同一事件，不同 Level
tracing::trace!(event = "llm_request", body = %full_body); // 开发调试用
tracing::debug!(event = "llm_request", model = %model, tokens = input_tokens); // 测试分析用
tracing::info!(event = "llm_request", model = %model); // 生产运行用
```

## 架构

```
┌─────────────────────────────────────────────────────────┐
│                    Runic Logger                         │
├─────────────┬──────────────┬─────────────┬──────────────┤
│   Console   │    File      │   Tracing   │   Metrics    │
│  (人类可读)  │ (JSON Lines) │  (OTel预留) │  (未来扩展)   │
└─────────────┴──────────────┴─────────────┴──────────────┘
```

### Console 输出
- 人类可读格式
- 带颜色区分 Level
- 生产环境默认开启 INFO 及以上

### File 输出
- JSON Lines 格式
- 包含完整结构化字段
- 便于 `jq` 查询分析

### Tracing (预留)
- OpenTelemetry 集成接口
- 分布式追踪支持

## 事件类型

### Agent 生命周期

| Event | Level | 字段 |
|-------|-------|------|
| `agent_start` | INFO | session_id, config |
| `agent_finish` | INFO | session_id, duration_ms, result_type |
| `max_turns_reached` | WARN | session_id, turns |
| `agent_error` | ERROR | session_id, error |

### LLM 交互

| Event | Level | 字段 |
|-------|-------|------|
| `llm_request` | INFO | model, messages_count, input_tokens |
| `llm_response` | INFO | model, output_tokens, duration_ms |
| `llm_error` | ERROR | model, error, retry_count |
| `llm_retry` | WARN | model, attempt, backoff_ms |

### 工具执行

| Event | Level | 字段 |
|-------|-------|------|
| `tool_call` | INFO | tool_name, session_id, turn |
| `tool_result` | INFO | tool_name, success, duration_ms |
| `tool_error` | ERROR | tool_name, error, arguments |
| `tool_timeout` | WARN | tool_name, timeout_secs |

### Session 操作

| Event | Level | 字段 |
|-------|-------|------|
| `session_message_added` | DEBUG | role, content_len, total_messages |
| `session_truncated` | INFO | old_len, new_len, removed_count |
| `session_cleared` | DEBUG | session_id |

## 配置

### 环境变量

```bash
# Level 控制
RUST_LOG=info                          # 全局默认 INFO
RUST_LOG=runic=debug                   # runic crate 使用 DEBUG
RUST_LOG=runic::agent=trace,runic=info # agent 模块详细，其他简略

# 输出控制
RUNIC_LOG_FILE=./logs/runic.jsonl      # 启用文件输出
RUNIC_LOG_CONSOLE=true                 # 启用控制台输出（默认）
```

### 使用示例

```bash
# 开发模式：详细日志到控制台
cargo run

# 调试特定问题：只看 agent 和工具
cargo run -- 2>&1 | grep -E "(agent|tool)"

# 生产模式：JSON Lines 到文件，控制台只显示警告
RUST_LOG=warn,runic=info RUNIC_LOG_FILE=./runic.log cargo run

# 分析日志：统计工具调用
jq 'select(.event == "tool_result") | .tool_name' runic.log | sort | uniq -c
```

## 实现细节

### 日志初始化

```rust
// src/logger.rs
pub fn init_logging() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    let console_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(true)
        .compact();

    let file_layer = fmt::layer()
        .json()
        .with_writer(make_writer);

    tracing_subscriber::registry()
        .with(filter)
        .with(console_layer)
        .with(file_layer)
        .init();
}
```

### 事件记录宏

```rust
// 标准事件记录
info!(
    event = "tool_call",
    tool_name = %name,
    session_id = %session_id,
    turn = turn,
    "calling tool"
);

// 带计时的事件
let start = Instant::now();
// ... 执行 ...
info!(
    event = "tool_result",
    tool_name = %name,
    success = result.is_ok(),
    duration_ms = start.elapsed().as_millis() as u64,
    "tool execution completed"
);

// 错误事件
error!(
    event = "tool_error",
    tool_name = %name,
    error = ?e,
    arguments = %args,
    "tool execution failed"
);
```

### Span 使用

```rust
// 创建上下文 span
let span = info_span!(
    "agent_run",
    session_id = %self.session.id(),
    max_turns = self.max_turns
);
let _enter = span.enter();

// span 内所有日志自动继承 session_id
info!(event = "agent_start", "agent run started");
```

## 最佳实践

### 1. Level 选择

- **TRACE**: Agent 循环每一步细节，最原始数据
- **DEBUG**: 开发时需要的详细状态
- **INFO**: 生产环境应记录的节点事件
- **WARN**: 需要注意但未阻断执行的情况
- **ERROR**: 执行失败，需要人工介入

### 2. 字段命名

- 使用 snake_case
- 布尔值用 `is_` 或 `success` 前缀
- 时间用 `*_ms` 或 `*_at` 后缀
- ID 用 `*_id` 后缀

### 3. Message 格式

- 使用小写开头，无句尾标点
- 聚焦"发生了什么"，字段承载"是什么"
- 示例: `"tool execution completed"` 而非 `"The tool was successfully executed."`

## 参考

- [OpenTelemetry Log Data Model](https://opentelemetry.io/docs/specs/otel/logs/data-model/)
- [tracing 文档](https://docs.rs/tracing/latest/tracing/)
- [Gemini CLI Telemetry](https://github.com/google-gemini/gemini-cli/tree/main/packages/core/src/telemetry)
