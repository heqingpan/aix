# 需求文档

## 简介

本功能旨在创建一个名为 `aix` 的命令行包装工具，能够解析并执行多种类型的 AI 代理命令（opencode、cursor、claude、kiro、iflow），支持通过命令模板简化参数构建过程。

## 术语表

- **Agent**: AI 代理工具，包括 opencode、cursor、claude、kiro、iflow 等不同类型的命令行工具
- **命令模板**: 存储在特定目录下的 Markdown 文件，包含预定义的命令结构和元数据
- **source_args**: 用户输入的原始参数字符串
- **final_args**: 经过模板解析和参数替换后的最终参数字符串
- **dry-run**: 模拟执行模式，只打印命令而不真正执行
- **command_name**: 命令名称，支持带路径分割字符（如 `/common/check`）

## 需求

### 需求1

**用户故事:** 作为开发者，我希望能够直接运行 `aix` 命令并传递简单的参数，在不使用命令模板的情况下直接执行目标 agent 命令。

#### 验收标准

1. WHEN 用户执行 `aix opencode "直接参数内容"` THEN 系统应执行 `opencode run "直接参数内容"`
2. WHEN 用户执行 `aix cursor --model gpt-4 "直接参数内容"` THEN 系统应执行 `cursor-agent --model gpt-4 -f -p "直接参数内容"`
3. WHEN 用户执行 `aix claude --model claude-3.5 "直接参数内容"` THEN 系统应执行 `claude --model claude-3.5 --dangerously-skip-permissions -p "直接参数内容"`
4. WHEN 用户执行 `aix kiro --model gpt-4 "直接参数内容"` THEN 系统应执行 `kiro-cli chat -a --no-interactive --model gpt-4 "直接参数内容"`
5. WHEN 用户执行 `aix iflow --model gpt-4 "直接参数内容"` THEN 系统应执行 `iflow -y -p --model gpt-4 "直接参数内容"`
6. WHEN 用户执行 `aix opencode --dry-run "测试参数"` THEN 系统应只打印执行的最终参数和最终命令，不真正执行

### 需求2

**用户故事:** 作为开发者，我希望能够使用命令模板功能，通过 `/command_name` 格式来加载预定义的命令模板并执行 agent 命令，支持带路径分割字符的命令名。

#### 验收标准

1. WHEN 用户执行 `aix opencode "/check-code 文件路径"` 且当前目录存在 `.opencode/command/check-code.md` THEN 系统应读取模板内容并打印命令模板路径信息
2. WHEN 用户执行 `aix cursor "/refactor 函数名"` 且当前目录不存在 `.cursor/commands/refactor.md` THEN 系统应从用户根目录 `~/.cursor/commands/refactor.md` 读取模板
3. WHEN 用户执行 `aix opencode "/common/refactor 函数名"` THEN 系统应查找 `.opencode/command/common/refactor.md` 或 `~/.config/opencode/command/common/refactor.md`
4. WHEN 用户执行 `aix claude "/utils/analyze-feature feature_name"` THEN 系统应查找 `.claude/commands/utils/analyze-feature.md` 或 `~/.claude/commands/utils/analyze-feature.md`
5. WHEN 模板文件不存在 THEN 系统应使用原始参数作为 final_args 执行命令

### 需求3

**用户故事:** 作为开发者，我希望能够解析命令模板的 Markdown 格式，提取出模板内容用于参数构建。

#### 验收标准

1. WHEN 命令模板包含完整的元数据和内容 THEN 系统应正确解析出元数据部分和模板内容部分
2. WHEN 命令模板只有内容没有元数据 THEN 系统应把整个文件内容作为模板内容
3. WHEN 命令模板解析失败 THEN 系统应使用原始参数作为 final_args 执行命令
4. WHEN 解析成功 THEN 系统应能够正确提取模板内容用于后续的参数替换

### 需求4

**用户故事:** 作为开发者，我希望命令模板能够支持参数占位符替换，将用户输入的参数动态嵌入到模板中。

#### 验收标准

1. WHEN 命令模板内容包含 `$ARGUMENTS` 占位符且用户提供了参数 args THEN 系统应将 `$ARGUMENTS` 替换为实际的 args 值
2. WHEN 命令模板内容不包含 `$ARGUMENTS` 占位符 THEN 系统应保持模板内容不变
3. WHEN 用户只提供命令名不提供参数 THEN 系统应将 `$ARGUMENTS` 替换为空字符串
4. WHEN 参数替换成功 THEN 系统应使用替换后的内容作为 final_args 执行目标命令

### 需求5

**用户故事:** 作为开发者，我希望能够通过 `--cmd-source` 参数指定从不同 agent 类型加载命令模板，实现模板的跨类型复用，正确处理不同类型的目录结构差异。

#### 验收标准

1. WHEN 用户执行 `aix kiro --cmd-source opencode "/check-code 参数"` THEN 系统应从 opencode 的命令目录（`.opencode/command/` 或 `~/.config/opencode/command/`）加载模板
2. WHEN 用户执行 `aix iflow --cmd-source cursor "/refactor 参数"` THEN 系统应从 cursor 的命令目录（`.cursor/commands/` 或 `~/.cursor/commands/`）加载模板
3. WHEN 用户执行 `aix opencode --cmd-source kiro "/analyze 参数"` THEN 系统应从 kiro 的命令目录（`.kiro/commands/` 或 `~/.kiro/commands/`）加载模板
4. WHEN 用户执行 `aix claude --cmd-source opencode "/sub/command 参数"` THEN 系统应从 opencode 目录查找 `.opencode/command/sub/command.md` 或 `~/.config/opencode/command/sub/command.md`
5. WHEN `--cmd-source` 参数未指定 THEN 系统应默认使用当前子命令对应的 agent 类型加载模板，且自动区分 opencode 使用 command 目录，其他类型使用 commands 目录

### 需求6

**用户故事:** 作为开发者，我希望在使用命令模板时，系统能够清晰地显示命令使用的来源和模板路径信息，正确区分 opencode 和其他类型的目录结构。

#### 验收标准

1. WHEN opencode 命令模板从当前目录加载成功 THEN 系统应打印 "使用命令: /command_name" 和 "命令模板路径: .opencode/command/{command_name_with_path}.md"
2. WHEN opencode 命令模板从用户根目录加载成功 THEN 系统应打印 "使用命令: /command_name" 和 "命令模板路径: ~/.config/opencode/command/{command_name_with_path}.md"
3. WHEN cursor 命令模板从当前目录加载成功 THEN 系统应打印 "使用命令: /command_name" 和 "命令模板路径: .cursor/commands/{command_name_with_path}.md"
4. WHEN cursor 命令模板从用户根目录加载成功 THEN 系统应打印 "使用命令: /command_name" 和 "命令模板路径: ~/.cursor/commands/{command_name_with_path}.md"
5. WHEN claude/kiro/iflow 命令模板加载成功 THEN 系统应打印对应的 commands 目录路径（非 command 目录）
6. WHEN command_name 包含路径分割符（如 `/common/check`） THEN 系统应在路径中正确显示为 `common/check.md`
7. WHEN 命令模板加载失败使用原始参数 THEN 系统不应打印命令模板路径信息
8. WHEN 未使用命令模板（直接传递参数）THEN 系统不应打印命令相关的提示信息

### 需求7

**用户故事:** 作为开发者，我希望能够使用 `--dry-run` 参数来查看将要执行的命令和参数，而不实际执行，便于调试和验证。

#### 验收标准

1. WHEN 用户执行任何 aix 命令并添加 `--dry-run` 参数 THEN 系统应打印 "最终参数: {final_args}"
2. WHEN 使用 `--dry-run` 参数 THEN 系统应打印 "最终命令: {target_command}"
3. WHEN 使用 `--dry-run` 参数 THEN 系统不应执行任何外部命令
4. WHEN 不使用 `--dry-run` 参数 THEN 系统应正常执行目标命令

### 需求8

**用户故事:** 作为开发者，我希望能够灵活地传递 `--model` 参数给不同的 agent 工具，且该参数是可选的。

#### 验收标准

1. WHEN 用户执行 `aix opencode "/command args"` 不带 `--model` 参数 THEN 系统应执行 `opencode run "{final_args}"`（不包含 model 参数）
2. WHEN 用户执行 `aix cursor --model gpt-4 "/command args"` THEN 系统应执行 `cursor-agent --model gpt-4 -f -p "{final_args}"`
3. WHEN 用户执行 `aix claude --model claude-3.5 "/command args"` THEN 系统应执行 `claude --model claude-3.5 --dangerously-skip-permissions -p "{final_args}"`
4. WHEN 用户执行 `aix kiro --model gpt-4 "/command args"` THEN 系统应执行 `kiro-cli chat -a --no-interactive --model gpt-4 "{final_args}"`
5. WHEN 用户执行 `aix iflow --model gpt-4 "/command args"` THEN 系统应执行 `iflow -y -p --model gpt-4 "{final_args}"`
