# Zellij i18n 国际化项目

## What This Is

Zellij 终端复用器的国际化（i18n）补丁项目。通过一个零依赖的 `zellij-i18n` crate，将所有默认插件的用户可见字符串替换为可翻译的键值查找，实现多语言支持。当前已完成英文和简体中文翻译。

## Core Value

Zellij 的所有用户可见界面文本都能正确显示为用户配置的语言，不再有英文硬编码字符串。

## Requirements

### Validated

- ✓ zellij-i18n crate 基础架构（Language enum, TranslationKey enum, t() 函数）— 已实现
- ✓ 英文翻译（en.rs）与源码硬编码字符串完全对应 — 已实现
- ✓ 简体中文翻译（zh_cn.rs）— 已实现
- ✓ KDL 配置解析 language 字段 — 已实现
- ✓ ModeInfo protobuf 序列化 language 字段 — 已实现
- ✓ status-bar 插件汉化 — 已实现并验证
- ✓ compact-bar 插件汉化 — 已实现
- ✓ tab-bar 插件汉化 — 已实现
- ✓ GitHub Actions CI/CD（ci.yml + integration.yml）— 已实现

### Active

- [ ] about 插件汉化（~300 字符串，含 release notes、tips）
- [ ] session-manager 插件汉化（~150 字符串）
- [ ] configuration 插件汉化（~80 字符串）
- [ ] layout-manager 插件汉化（~80 字符串）
- [ ] share 插件汉化（~60 字符串）
- [ ] plugin-manager 插件汉化（~40 字符串）
- [ ] multiple-select 插件汉化（~15 字符串）
- [ ] strider 插件汉化（~10 字符串）
- [ ] link 插件汉化（~3 字符串）

### Out of Scope

- fixture-plugin-for-tests — 测试用插件，无用户可见字符串
- RTL 语言支持 — 当前只支持 LTR（中英都是 LTR）
- 运行时语言切换 — 需要重启 Zellij 才能切换语言
- 插件开发者 API — 不改变 zellij-tile 的公共 API

## Context

- Zellij v0.44.0，Rust 1.92.0，19 个 workspace 成员
- 12 个默认 WASM 插件编译为 wasm32-wasip1 目标
- 插件通过 protobuf 接收 ModeInfo（含 language 字段）
- 插件 load() 接收 PluginUserConfiguration（仅 layout 定义的键）
- 插件 update() 接收 Event::ModeUpdate（含 ModeInfo，有 language）
- 项目以 git patch 形式提交给上游

### 已发现并修复的关键 Bug

1. **status-bar load() 无法获取 language** — 全局 language 未注入插件配置 BTreeMap
2. **status-bar update() 忽略 ModeInfo.language** — 存了 mode_info 但未更新 self.language
3. **dev 模式 WASM 不复制到 assets** — xtask 只在 release 模式执行 move_plugin_to_assets
4. **debug 二进制被 macOS kill** — 1GB debug 二进制触发 macOS 内存保护

## Constraints

- **零依赖**: zellij-i18n crate 不能引入任何外部依赖
- **最小侵入**: 对 Zellij 上游代码的修改尽量小，便于 review
- **WASM 兼容**: 所有翻译代码必须能在 wasm32-wasip1 目标编译
- **上游兼容**: patch 必须能干净应用到 zellij-org/zellij 最新 main

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| 独立 zellij-i18n crate | 零依赖、清晰分离、易于测试 | ✓ Good |
| TranslationKey 枚举 + match | 编译时穷举检查、零运行时开销 | ✓ Good |
| 从 ModeInfo.language 读取语言 | 避免修改插件加载机制 | ✓ Good |
| git patch 提交方式 | 对上游侵入最小 | ✓ Good |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd:transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

---
*Last updated: 2026-04-04 after initialization*
