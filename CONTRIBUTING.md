# 参与开发

## 启动

参见[开发指南](docs/development.md)。使用Node.js 22.12+、Rust stable MSVC与Windows桌面C++工具链。克隆仓库后运行npm.cmd ci、npm.cmd run tauri dev。

## 提交变更

描述触发问题、修改后的行为及验证结果。界面修改附截图；桌面交互附Windows版本、显示器缩放和复现步骤。新增持久化字段提供迁移并验证旧备份恢复。账号密码只使用虚构测试数据。

```powershell
npm.cmd run build
cargo test --manifest-path src-tauri/Cargo.toml --lib
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
```

交互改动按涉及范围运行tests目录中的Playwright脚本；浏览器使用本机Microsoft Edge。测试使用隔离数据库或模拟IPC。架构入口见[架构文档](docs/architecture.md)。

## 问题反馈
提供应用版本、系统版本、复现步骤和预期结果。功能建议说明实际使用场景。漏洞反馈见[SECURITY.md](SECURITY.md)。
