# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-04-04)

**Core value:** Zellij 的所有用户可见界面文本都能正确显示为用户配置的语言
**Current focus:** Phase 1 — About 页面汉化

## Current Phase

**Phase 0:** ✓ Complete (基础设施 + 核心状态栏)
**Phase 1:** Pending (About 页面汉化)

## Session Context

- Binary deployed to `~/.local/bin/zellij` (39MB release)
- Config: `~/.config/zellij/config.kdl` with `language "zh-CN"`
- Source: `~/Projects/zellij-i18n/` (feat/i18n-support branch)
- GitHub: `huiyi9420/zellij-i18n`

## Discovered Issues

1. ✓ status-bar update() 未同步 language → 已修复
2. ✓ tab-bar 无 i18n → 已添加
3. ✓ dev 模式 WASM 不复制到 assets → 手动复制 workaround
4. ✓ 1GB debug binary 被 macOS kill → 使用 release build
5. ✓ macOS 缓存 bad binary → rm + cp 解决

## Key Paths

| Path | Purpose |
|------|---------|
| `zellij-i18n/src/lib.rs` | TranslationKey enum |
| `zellij-i18n/src/en.rs` | English translations |
| `zellij-i18n/src/zh_cn.rs` | Chinese translations |
| `zellij-server/src/screen.rs:5010` | Sets ModeInfo.language |
| `zellij-utils/src/plugin_api/event.rs` | Protobuf serialization |
| `default-plugins/status-bar/src/main.rs` | Status bar plugin |
| `default-plugins/compact-bar/` | Compact bar plugin |
| `default-plugins/tab-bar/` | Tab bar plugin |

---
*State initialized: 2026-04-04*
