# v0.1.8 设计说明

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


## v0.1.8 build script fix

- `jiuliu-build.bat` is now ASCII-only and uses Windows CRLF line endings.
- Removed fragile `vswhere` parsing from the batch file; Cargo/Tauri performs the authoritative toolchain check.
- The source package contains exactly one `.bat` file.


## v0.1.8
- Fixed Windows batch control flow: `pnpm` resolves to `pnpm.CMD`, so checks now use `call pnpm --version` to return control to `jiuliu-build.bat`.

## v0.1.8

- Move `onlyBuiltDependencies` from the deprecated `package.json#pnpm` field to `pnpm-workspace.yaml` for pnpm 12.
- Explicitly allow the `esbuild` install script so a clean checkout can be built by double-clicking `jiuliu-build.bat` without running `pnpm approve-builds` manually.

## v0.1.8 build fix
- pnpm 12 uses `allowBuilds` as the preferred build-script allowlist.
- `pnpm-workspace.yaml` now explicitly allows `esbuild` to run its required postinstall script.

## v0.1.8
The release builder now treats application compilation and installer packaging as separate stages. This avoids reporting the whole build as failed when Tauri's first-run NSIS tool download times out. The plain executable is copied to `release-output` before installer bundling, and NSIS is retried up to three times.
