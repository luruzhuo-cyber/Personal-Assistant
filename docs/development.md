# 开发指南

Windows安装Node.js 22.12+、Rust stable MSVC、C++桌面Build Tools、Windows SDK和WebView2。克隆仓库进入项目根目录：

```powershell
npm.cmd ci
npm.cmd run tauri dev
```

开发服务默认1420端口。退出托盘中的应用或在开发终端Ctrl+C结束。PowerShell使用npm.cmd可以直接调用Windows命令入口。

```powershell
npm.cmd run build
cargo test --manifest-path src-tauri/Cargo.toml --lib
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
```

交互测试使用Playwright和本机Edge，例如node tests/tools.mjs、node tests/goal-drag.mjs、node tests/draft-view-state.mjs。各脚本使用独立端口，模拟IPC测试与真实Tauri测试分别记录。真实测试使用独立应用标识和数据目录。

开发数据与安装版沿用io.partner.desktop应用标识，测试账号使用虚构内容。保险箱独立DPAPI加密，普通数据库备份及JSON/Markdown不包含账号记录。

构建Windows安装包：npm.cmd run tauri build -- --bundles nsis。产物在src-tauri/target/release/bundle/nsis。发布前执行[验收清单](release-checklist.md)。
