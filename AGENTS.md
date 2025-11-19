# Rust 项目 Agent 指南

## 构建命令
- `cargo build` - 构建项目
- `cargo run` - 运行项目
- `cargo test` - 运行所有测试
- `cargo test <test_name>` - 运行单个测试
- `cargo clippy` - 代码检查
- `cargo fmt` - 代码格式化

## 代码风格指南
- 使用 `cargo fmt` 进行格式化
- 使用 `cargo clippy` 进行代码检查
- 遵循 Rust 2024 edition 规范
- 函数命名使用 snake_case
- 类型命名使用 PascalCase
- 常量使用 SCREAMING_SNAKE_CASE
- 使用 `?` 操作符进行错误处理
- 优先使用 `Result<T, E>` 而非 panic