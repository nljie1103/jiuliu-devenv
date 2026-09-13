# v0.1.9 Product Notes

## Product boundary

Jiuliu DevEnv is a Windows developer-environment asset manager, not only a language runtime manager.

Six top-level asset categories:

1. Runtime
2. Toolchain
3. IDE / Editor
4. AI Development Tools
5. Base Development Tools
6. Services & SDK

The left sidebar remains only Home / Installed / Install / Settings. Categories live inside Installed and Install pages.

## Data model

Category -> Product family -> records.

A record may be:

- runtime
- alias
- alternate
- companion
- installation
- suite
- toolchain
- sdk
- runtime-component
- application
- cli
- service

`active=true` means the actual primary PATH entry currently selected by Windows for that family.

## Storage rules

No application should create random folders.

Planned root:

`%LOCALAPPDATA%\Jiuliu\DevEnv`

Managed environments may be moved to another drive in v0.2.

Staging is transactional and disposable. Cache must always be safe to delete. Downloads are deleted by default after successful installation. External files are never deleted by default.

v0.1.9 stays read-only and does not create these planned directories.

## Build rule

Only one batch file is shipped: `jiuliu-build.bat`.
NSIS is offline-cache only; missing cache means installer bundling is skipped instead of downloading repeatedly.
