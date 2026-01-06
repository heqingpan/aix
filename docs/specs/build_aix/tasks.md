# 任务列表

- [X] 1. 配置项目依赖
  - 在 Cargo.toml 中添加 clap、serde_yaml、anyhow、dirs 依赖
  - 在 Cargo.toml 的 [dev-dependencies] 中添加 tempfile 依赖
  - _需求: 1, 2, 3, 4, 5, 6, 7, 8_

- [X] 2. 创建 Agent 模块基础结构
  - 在 src/agent.rs 中定义 AgentType 枚举（OpenCode、Cursor、Claude、Kiro、Iflow）
  - 在 src/agent.rs 中实现 AgentType::command_dir() 方法（opencode 返回 "command"，其他返回 "commands"）
  - 在 src/agent.rs 中实现 AgentType::local_config_dir() 方法（返回当前目录配置目录）
  - 在 src/agent.rs 中实现 AgentType::home_config_dir() 方法（返回用户根目录配置目录）
  - 在 src/main.rs 中声明 mod agent
  - _需求: 1, 2, 5, 8_

- [X] 3. 实现命令构建功能
   - 在 src/agent.rs 中为 AgentType 实现 build_command() 方法
   - 实现不同 agent 类型的命令构建逻辑（opencode run、cursor-agent -f -p、claude --dangerously-skip-permissions -p、kiro-cli chat -a --no-interactive、iflow -y -p）
   - 支持可选的 model 参数
   - _需求: 1, 8_

- [X] 4. 创建 CLI 模块
   - 在 src/cli.rs 中定义 ParsedCommand 枚举（Template 和 Direct 变体）
   - 在 src/cli.rs 中定义 Cli 结构体（使用 clap derive）
   - 在 src/cli.rs 中定义 AgentCommand 枚举（包含 5 个子命令，每个子命令包含 model、cmd_source、source_args）
   - 在 src/main.rs 中声明 mod cli
   - _需求: 1, 2, 5, 7, 8_

- [X] 5. 创建模板模块基础结构
  - 在 src/template.rs 中定义 TemplateLoadResult 结构体
  - 在 src/template.rs 中定义 ParsedTemplate 结构体
  - 在 src/main.rs 中声明 mod template
  - _需求: 2, 3, 4_

- [X] 6. 实现命令解析功能
   - 在 src/cli.rs 中实现 parse_command() 函数
   - 实现判断 source_args 是否以 "/" 开头的逻辑
   - 实现提取 command_name 和 args 的逻辑（支持第一个空格分割）
   - 实现 ParsedCommand 的构造
   - _需求: 2_

- [X] 7. 实现命令模板加载功能
   - 在 src/template.rs 中实现 load_template() 函数
   - 实现确定 agent 类型的逻辑（优先使用 cmd_source）
   - 实现构建文件路径的逻辑（支持带路径分割符的命令名）
   - 实现从当前目录加载模板的逻辑（区分 opencode 的 command 目录和其他的 commands 目录）
   - 实现从用户根目录加载模板的逻辑（opencode 使用 ~/.config/opencode/command/，其他使用 ~/.xxx/commands/）
   - 实现加载顺序逻辑（先当前目录，再用户根目录）
   - _需求: 2, 5_

- [X] 8. 实现模板解析功能
   - 在 src/template.rs 中实现 parse_template() 函数
   - 实现检查是否以 "---" 开头的逻辑
   - 实现查找第二个 "---" 的逻辑
   - 实现提取元数据和内容的逻辑（使用 serde_yaml 解析元数据）
   - 实现整个内容作为模板内容的逻辑（无元数据情况）
   - _需求: 3_

- [X] 9. 实现参数构建功能
  - 在 src/template.rs 中实现 build_final_args() 函数
  - 实现将模板内容中的 "$ARGUMENTS" 替换为 args 的逻辑
  - 实现无占位符时保持模板内容不变的逻辑
  - 实现空参数替换逻辑（将 "$ARGUMENTS" 替换为空字符串）
  - _需求: 4_

- [X] 10. 创建执行器模块
  - 在 src/executor.rs 中定义 ExecuteRequest 结构体
  - 在 src/main.rs 中声明 mod executor
  - _需求: 1, 7_

- [X] 11. 实现命令执行功能
   - 在 src/executor.rs 中实现 execute_command() 函数
   - 实现调用 AgentType::build_command() 构建命令的逻辑
   - 实现添加 model 参数到命令的逻辑
   - 实现添加 final_args 到命令的逻辑
   - 实现使用 std::process::Command 执行命令的逻辑
   - _需求: 1, 8_

- [X] 12. 实现命令信息打印功能
  - 在 src/executor.rs 中实现 print_command_info() 函数
  - 实现打印 "最终参数: {final_args}" 的逻辑
  - 实现打印 "最终命令: {target_command}" 的逻辑
  - _需求: 6, 7_

- [X] 13. 实现命令模板路径打印功能
   - 在 src/template.rs 中实现 print_template_info() 函数
   - 实现打印 "使用命令: /command_name" 的逻辑
   - 实现打印 "命令模板路径: {path}" 的逻辑
   - 实现区分 opencode 和其他类型的路径显示逻辑
   - 实现带路径分割符的命令名的路径显示逻辑（如 /common/check 显示为 common/check.md）
   - _需求: 6_

- [ ] 14. 实现主流程协调
  - 在 src/main.rs 中实现主函数流程
  - 实现解析 CLI 参数的逻辑
  - 实现判断 dry-run 参数的逻辑
  - 实现调用 parse_command() 的逻辑
  - 实现根据 ParsedCommand 分支处理的逻辑
  - 实现调用 load_template() 的逻辑
  - 实现调用 parse_template() 的逻辑
  - 实现调用 build_final_args() 的逻辑
  - 实现调用 print_template_info() 的逻辑（模板加载成功时）
  - 实现调用 execute_command() 或 print_command_info() 的逻辑（根据 dry-run 判断）
  - 实现错误处理逻辑（使用 anyhow）
  - _需求: 1, 2, 3, 4, 5, 6, 7, 8_

- [ ] 15. 测试直接参数模式
  - 为 CLI 模块编写测试用例，测试直接参数解析
  - 为执行器模块编写测试用例，测试不同 agent 类型的命令构建和执行
  - 测试 model 参数为空和有值的情况
  - 测试 dry-run 模式
  - _需求: 1, 7, 8_

- [ ] 16. 测试命令模板模式
  - 为模板模块编写测试用例，测试命令解析（/command_name 格式）
  - 为模板模块编写测试用例，测试模板加载（当前目录和用户根目录）
  - 为模板模块编写测试用例，测试带路径分割符的命令名
  - 为模板模块编写测试用例，测试不同类型的目录结构（opencode 的 command vs 其他的 commands）
  - 使用 tempfile 创建临时测试文件
  - _需求: 2, 5_

- [ ] 17. 测试模板解析功能
  - 为模板模块编写测试用例，测试带元数据的模板解析
  - 为模板模块编写测试用例，测试不带元数据的模板解析
  - 为模板模块编写测试用例，测试解析失败的情况
  - _需求: 3_

- [ ] 18. 测试参数构建功能
  - 为模板模块编写测试用例，测试 $ARGUMENTS 占位符替换
  - 为模板模块编写测试用例，测试无占位符的情况
  - 为模板模块编写测试用例，测试空参数替换
  - _需求: 4_

- [ ] 19. 测试跨类型命令加载
  - 为模板模块编写测试用例，测试 --cmd-source 参数
  - 测试从不同 agent 类型加载模板的逻辑
  - 测试目录结构差异的处理（opencode vs 其他类型）
  - _需求: 5_

- [ ] 20. 测试命令信息打印
  - 为执行器模块编写测试用例，测试 dry-run 模式的命令打印
  - 测试最终参数和最终命令的打印格式
  - _需求: 7_

- [ ] 21. 测试完整流程
  - 集成测试，测试直接参数模式的完整流程
  - 集成测试，测试命令模板模式的完整流程（模板加载成功）
  - 集成测试，测试命令模板模式的完整流程（模板加载失败，回退到直接参数）
  - 测试不同 agent 类型的完整流程
  - 测试带 model 参数和不带 model 参数的情况
  - 测试 dry-run 模式下的完整流程
  - _需求: 1, 2, 3, 4, 5, 6, 7, 8_

- [ ] 22. 代码格式化和检查
  - 运行 cargo fmt 格式化代码
  - 运行 cargo clippy 进行代码检查
  - 修复 clippy 警告
  - _需求: 全部_
