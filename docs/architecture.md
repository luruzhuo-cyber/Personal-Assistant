# Partner 架构

React + TypeScript负责侧栏和业务界面，Tauri 2/Rust负责桌面能力、受控IPC及持久化。

- src/features/planning：目标树、每日任务、时间条、复盘与拖拽。
- src/features/ideas、knowledge：灵感分类与知识内化。
- src/features/tools：番茄钟与保险箱界面。
- src/features/settings：外观、数据导出、备份及单条找回。
- src-tauri/src/desktop、platform：窗口定位、托盘、全局快捷键、边缘采样和原生材质。
- src-tauri/src/storage：SQLite事务、迁移、仓储、导出与番茄钟状态。
- src-tauri/src/tools：Windows DPAPI保险箱和原生剪贴板。
- src-tauri/migrations：数据库演进；恢复旧备份后执行兼容迁移。

业务数据保存在系统应用数据目录的SQLite。账号保险箱为独立DPAPI加密文件，不进入普通导出。设置也进入数据库；浏览器存储只用于外观缓存、界面状态及普通草稿恢复，不保存保险箱密码草稿。

隐藏策略区分主动隐藏与自动隐藏。固定、编辑、拖拽及工具编辑分别保护自动隐藏；主动隐藏保留用户控制。番茄钟由Rust后台检查，界面关闭或切换模块后仍运行；暂停或完成通过事务保存区间并与普通任务计时互斥。
