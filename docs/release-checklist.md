# Windows 首版发布验收

状态：v0.1.0 候选安装包已生成，GitHub Release 草稿已建立，等待交互式环境最终验收后公开。

## 已完成的自动验证

- [x] package.json、Cargo.toml、tauri.conf.json 版本一致：0.1.0
- [x] Windows CI：前端生产构建、Rust 检查与 36 项单元测试通过
- [x] NSIS 安装包生成及 SHA256 校验文件
- [x] 全新 GitHub Windows runner：静默安装、安装版启动且保持运行
- [x] 同版本重新安装保留应用数据标记
- [x] 静默卸载移除应用程序
- [x] 字体许可证附带；截图和静音演示使用虚构数据
- [x] GitHub Release 草稿附带安装包和校验文件

证据：[CI](https://github.com/luruzhuo-cyber/Personal-Assistant/actions/runs/51522063385)、[安装与构建工作流](https://github.com/luruzhuo-cyber/Personal-Assistant/actions/runs/51522063274)、[安装测试报告附件](https://github.com/luruzhuo-cyber/Personal-Assistant/actions/runs/51522063274/artifacts/17741947810)。候选源码提交：7f8b42457bde074436240c2480ee3b60b6e1acde。

## 公开发布前的交互式验收

- [ ] 普通 Windows 用户环境：首次安装、WebView2、快捷方式与首次设置
- [ ] 安装版快捷键、边缘呼出、多屏/DPI、固定与隐藏
- [ ] 登录后开机自启、原生通知可见、番茄钟完成提醒
- [ ] 安装版四模块、草稿、数据库及保险箱备份恢复
- [ ] 不同版本升级后数据库与保险箱可读取（首版尚无旧公开版本）
- [ ] 从 Release 草稿下载附件核对校验和，完成上述验收后公开发布

runner 含开发工具；其安装测试不等同于普通用户机器的交互验收。同版本重装不等同于跨版本升级。

macOS、Linux 由对应平台加密存储、剪贴板、桌面交互适配与验收单独推进。
