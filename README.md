# Partner

随时呼出的个人工作侧栏，把目标、行动、灵感与每天真正掌握的知识连起来。

![Partner 深松绿侧栏](docs/screenshots/four-reference-v2/tasks-400.png)

[观看四模块演示](docs/media/partner-demo.webm)

## 功能

- **规划**：多层目标拆解、完成进度和整框拖拽重组。
- **任务**：每日清单、目标关联、计时、今日时间条与每日复盘。
- **灵感**：随手记录文字和链接，自定义分类，转为任务或知识草稿。
- **内化**：用自己的话记录所学，定时通知与历史回顾。
- **桌面工具**：番茄钟、账号保险箱，位于右下角工具入口。
- **本地数据**：草稿恢复、备份、单条找回、JSON和Markdown导出。

## 安装与首次设置

在[Releases](https://github.com/luruzhuo-cyber/Personal-Assistant/releases) 页面选择版本，下载 Windows `-setup.exe` 安装程序并运行。启动 Partner 后，在右侧侧栏的设置中选择外观、快捷键、边缘呼出和开机自启；在内化模块设置每日提醒时间。

默认快捷键 **Ctrl+Shift+Space**。鼠标停在桌面右侧外边缘约0.3秒可呼出。固定按钮保持侧栏显示；Esc或右上角隐藏按钮可收起。底部工具入口打开番茄钟和账号保险箱。

[完整使用说明](docs/user-guide.md) · [开发指南](docs/development.md) · [架构](docs/architecture.md) · [贡献指南](CONTRIBUTING.md)

## 开发运行

Windows 环境：Node.js 22.12+、Rust stable MSVC、C++ Build Tools桌面工作负载、Windows SDK及WebView2。

```powershell
git clone https://github.com/luruzhuo-cyber/Personal-Assistant.git
Set-Location Personal-Assistant
npm.cmd ci
npm.cmd run tauri dev
```

```powershell
npm.cmd run build
cargo test --manifest-path src-tauri/Cargo.toml --lib
npm.cmd run tauri build -- --bundles nsis
```

## 数据与备份

设置 → 数据与恢复可查看存储位置，创建备份、整库恢复、找回单条记录和导出内容。账号保险箱使用当前Windows用户加密，提供独立加密备份；请在创建备份的Windows账户中恢复。普通数据备份和导出覆盖四模块及复盘，保险箱请使用其专属备份。

## 许可证

[MIT](LICENSE)。字体许可见 [THIRD_PARTY_FONTS.md](THIRD_PARTY_FONTS.md)。

