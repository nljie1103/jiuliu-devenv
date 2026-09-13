DevEnv Scanner v0.1.0 (Windows x64)
===================================

定位：Windows 开发环境管理器的第一版只读扫描器。

当前功能：
- 扫描 Python / Node.js / Java/JDK / PHP / Git
- 扫描 C/C++ Toolchain (MSVC / GCC / Clang)
- 扫描 CMake / Ninja / .NET / Go / Rust
- 分析 PATH 中重复项和失效项
- 检查 JAVA_HOME 等常见开发环境变量
- 检查 Python Launcher 与 Microsoft Store Python Alias 冲突
- 展示多版本/多路径风险
- 导出 JSON 扫描报告

安全原则：
- v0.1.0 是只读版本，不修改 PATH、注册表、开发环境或任何项目文件。
- 不上传扫描信息；界面和扫描服务仅绑定 127.0.0.1 本机回环地址。
- 软件会调用系统中的 where.exe、reg.exe 以及已发现工具的 --version/-version 命令进行识别。

界面：
- 单 EXE 内嵌前端。
- 启动后优先使用 Microsoft Edge App Mode 显示独立窗口。
- Windows 11 默认自带 Edge，无需额外运行时。

注意：
- 当前 EXE 未进行商业代码签名，因此 Windows SmartScreen 可能显示“未知发布者”。
- 这是 Preview 版；扫描结果请用于诊断，不会自动清理环境。

后续规划：
v0.2 Runtime Manager：官方源版本列表、下载安装、卸载、全局切换。
v0.3 Project Environment：项目级版本锁定与 shim。
v0.4 Environment Doctor：PATH/JAVA_HOME 等可撤销修复。
