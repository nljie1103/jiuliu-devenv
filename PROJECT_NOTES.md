# v0.1.2 设计说明

## 产品结构

侧边栏保持四项：

1. 首页
2. 已安装环境
3. 安装新环境
4. 设置

不要在早期版本加入过多一级菜单。Toolchain、PATH、Provider 等高级能力应作为上述页面的二级内容。

## v0.2 Provider 接口方向

建议 Rust 层逐步拆分：

```text
src-tauri/src/
  scanner/
  providers/
    python.rs
    node.rs
    java.rs
    php.rs
  runtime/
  shims/
  transaction/
  registry/
```

Provider 应至少具有：

- list_remote_versions
- detect_installed
- resolve_download
- verify_package
- install
- uninstall

在 Transaction/Undo 完成前，不允许 UI 提供真实的一键清理操作。
