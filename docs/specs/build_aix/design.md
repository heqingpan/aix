# 设计文档

## 概述

aix 是一个命令行包装工具，用于解析和执行多种类型的 AI 代理命令（opencode、cursor、claude、kiro、iflow）。核心功能包括：
- 支持直接参数传递和命令模板两种模式
- 支持命令模板的元数据解析和参数占位符替换
- 支持带路径分割符的命令名
- 支持跨类型的命令模板加载
- 支持 dry-run 模式用于调试
- 支持可选的 model 参数

## 架构

系统采用模块化设计，主要包含以下模块：

1. **cli**: 命令行参数解析和路由
2. **agent**: Agent 类型定义和配置
3. **template**: 命令模板加载和解析
4. **executor**: 命令执行器

### 架构图

```mermaid
graph TB
    A[CLI 输入] --> B[CLI 模块]
    B --> C{解析命令格式}
    C -->|/command_name 格式| D[模板加载流程]
    C -->|其他格式| E[直接参数流程]
    D --> F[模板解析模块]
    F --> G[参数构建模块]
    G --> H[命令执行模块]
    E --> H
    H --> I{dry-run?}
    I -->|是| J[打印命令]
    I -->|否| K[执行命令]
```

## 核心流程

```mermaid
flowchart TD
    Start([开始]) --> ParseArgs[解析 CLI 参数]
    ParseArgs --> CheckDryRun{dry-run?}
    CheckDryRun -->|是| SetDryRun[设置 dry-run 模式]
    CheckDryRun -->|否| ParseCommand[解析 source_args]
    SetDryRun --> ParseCommand
    ParseCommand --> CheckFormat{是 /command 格式?}
    CheckFormat -->|是| LoadTemplate[加载命令模板]
    CheckFormat -->|否| UseDirect[使用原始参数]
    LoadTemplate --> TemplateExists{模板存在?}
    TemplateExists -->|否| UseDirect
    TemplateExists -->|是| ParseTemplate[解析模板内容]
    ParseTemplate --> ParseSuccess{解析成功?}
    ParseSuccess -->|否| UseDirect
    ParseSuccess -->|是| ReplaceArgs[替换 $ARGUMENTS]
    ReplaceArgs --> BuildFinal[构建 final_args]
    UseDirect --> BuildFinal
    BuildFinal --> BuildCommand[构建最终命令]
    BuildCommand --> DryRunCheck{dry-run?}
    DryRunCheck -->|是| PrintCommand[打印命令信息]
    DryRunCheck -->|否| ExecuteCommand[执行命令]
    PrintCommand --> End([结束])
    ExecuteCommand --> End
```

## 流程详细说明

### 1. 命令解析流程

根据用户输入的 source_args 解析出命令名和参数，或判断为直接参数模式。

#### 输入
- `source_args: String` - 用户输入的原始参数字符串

#### 输出
```rust
enum ParsedCommand {
    Template {
        command_name: String,  // 命令名，可能包含路径，如 "common/check"
        args: String,           // 命令参数
    },
    Direct(String),             // 直接参数
}
```

#### 处理逻辑
1. 检查 source_args 是否以 `/` 开头
2. 如果以 `/` 开头，提取第一个空格前的内容作为 command_name，剩余作为 args
3. 如果不以 `/` 开头，则整个 source_args 作为直接参数

### 2. 命令模板加载流程

根据 agent 类型和命令名加载对应的命令模板文件。

#### 输入
```rust
struct TemplateLoadRequest {
    agent_type: AgentType,      // Agent 类型
    command_name: String,       // 命令名，可能包含路径
    cmd_source: Option<AgentType>, // 可选的命令来源类型
}
```

#### 输出
```rust
struct TemplateLoadResult {
    template_content: Option<String>,  // 模板内容
    template_path: Option<String>,     // 模板文件路径
}
```

#### 处理逻辑
1. 确定要加载的 agent 类型（使用 cmd_source 或默认 agent_type）
2. 根据命令名构建文件路径（将 `/` 替换为 `/`）
3. 确定目录名称：opencode 使用 `command`，其他类型使用 `commands`
4. 构建当前目录路径：`.{agent_type}/{directory_name}/{command_name}.md`
5. 构建用户根目录路径：
   - opencode: `~/.config/opencode/command/{command_name}.md`
   - 其他: `~/.{agent_type}/commands/{command_name}.md`
6. 尝试按顺序加载，加载成功则返回内容和路径

### 3. 模板解析流程

从命令模板文件中提取出模板内容，支持带元数据和不带元数据两种格式。

#### 输入
- `template_content: String` - 模板文件内容

#### 输出
```rust
struct ParsedTemplate {
    metadata: Option<HashMap<String, String>>,  // 元数据
    content: String,                            // 模板内容
}
```

#### 处理逻辑
1. 检查是否以 `---` 开头
2. 如果以 `---` 开头，查找第二个 `---`，提取元数据和内容
3. 如果不以 `---` 开头，整个内容作为模板内容

### 4. 参数构建流程

将模板内容与用户参数整合，替换占位符生成最终参数。

#### 输入
```rust
struct BuildRequest {
    template_content: String,  // 模板内容
    args: String,              // 用户参数
}
```

#### 输出
- `final_args: String` - 最终参数字符串

#### 处理逻辑
1. 将模板内容中的 `$ARGUMENTS` 替换为 args
2. 如果没有 `$ARGUMENTS`，直接使用模板内容

### 5. 命令执行流程

构建并执行最终的 agent 命令。

#### 输入
```rust
struct ExecuteRequest {
    agent_type: AgentType,      // Agent 类型
    model: Option<String>,       // 可选的模型参数
    final_args: String,          // 最终参数
    dry_run: bool,               // 是否为 dry-run 模式
}
```

#### 输出
- 无返回值，直接执行命令或打印命令信息

#### 处理逻辑
1. 根据 agent_type 构建基础命令
2. 如果提供 model 参数，添加到命令中
3. 添加 final_args 到命令中
4. 如果 dry_run 为 true，打印命令信息
5. 如果 dry_run 为 false，执行命令

## 模块

### 模块组织方式

系统将分为以下核心模块:

1. **CLI 模块** (`src/cli.rs`) - 负责命令行参数解析、子命令路由和参数验证
2. **Agent 模块** (`src/agent.rs`) - 定义 Agent 类型和对应的配置信息
3. **模板模块** (`src/template.rs`) - 负责命令模板的加载、解析和处理
4. **执行器模块** (`src/executor.rs`) - 负责构建和执行最终的 agent 命令
5. **主模块** (`src/main.rs`) - 程序入口和模块协调

### 流程与模块的关系

1. **命令解析流程**: 在 CLI 模块实现
2. **命令模板加载流程**: 在模板模块实现
3. **模板解析流程**: 在模板模块实现
4. **参数构建流程**: 在模板模块实现
5. **命令执行流程**: 在执行器模块实现

### 核心数据结构

```rust
// Agent 类型枚举
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AgentType {
    OpenCode,
    Cursor,
    Claude,
    Kiro,
    Iflow,
}

impl AgentType {
    // 获取目录名称：opencode 返回 "command"，其他返回 "commands"
    pub fn command_dir(&self) -> &str;

    // 获取当前目录下的配置目录路径
    pub fn local_config_dir(&self) -> &'static str;

    // 获取用户根目录下的配置目录路径
    pub fn home_config_dir(&self) -> &'static str;

    // 构建最终命令
    pub fn build_command(&self, model: Option<&str>, args: &str) -> String;
}

// 解析后的命令
#[derive(Debug, Clone)]
pub enum ParsedCommand {
    Template {
        command_name: String,
        args: String,
    },
    Direct(String),
}

// 模板加载结果
#[derive(Debug, Clone)]
pub struct TemplateLoadResult {
    pub content: String,
    pub path: String,
}

// 解析后的模板
#[derive(Debug, Clone)]
pub struct ParsedTemplate {
    pub metadata: Option<serde_yaml::Value>,
    pub content: String,
}

// CLI 参数
#[derive(Debug, Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub agent: AgentCommand,

    #[arg(short, long)]
    pub dry_run: bool,
}

#[derive(Debug, Subcommand)]
pub enum AgentCommand {
    OpenCode {
        #[arg(short, long)]
        model: Option<String>,

        #[arg(short, long, value_name = "SOURCE")]
        cmd_source: Option<String>,

        source_args: String,
    },
    Cursor {
        #[arg(short, long)]
        model: Option<String>,

        #[arg(short, long, value_name = "SOURCE")]
        cmd_source: Option<String>,

        source_args: String,
    },
    Claude {
        #[arg(short, long)]
        model: Option<String>,

        #[arg(short, long, value_name = "SOURCE")]
        cmd_source: Option<String>,

        source_args: String,
    },
    Kiro {
        #[arg(short, long)]
        model: Option<String>,

        #[arg(short, long, value_name = "SOURCE")]
        cmd_source: Option<String>,

        source_args: String,
    },
    Iflow {
        #[arg(short, long)]
        model: Option<String>,

        #[arg(short, long, value_name = "SOURCE")]
        cmd_source: Option<String>,

        source_args: String,
    },
}
```

## 依赖管理

### 核心依赖

```toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }
serde_yaml = "0.9"
anyhow = "1.0"
```

### 依赖选择理由

- **clap (4.5):** 提供强大的命令行参数解析功能，支持 derive 宏简化代码，类型安全且易于维护
- **serde_yaml (0.9):** 用于解析命令模板中的 YAML 元数据部分，提供序列化和反序列化支持
- **anyhow (1.0):** 提供简洁的错误处理机制，便于错误上下文传递和调试

### 文件操作

系统需要频繁进行文件读取操作，使用 Rust 标准库的 `std::fs` 和 `std::path` 模块：

- `std::fs::read_to_string` - 读取文件内容
- `std::path::PathBuf` - 构建文件路径
- `dirs::home_dir` - 获取用户根目录

需要添加：
```toml
dirs = "5.0"
```

### 测试依赖

```toml
[dev-dependencies]
tempfile = "3.10"
```

**tempfile**: 用于创建临时目录和文件，便于测试模板加载功能
