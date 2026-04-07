# Roadmap: Zellij i18n

## Overview

**8 phases** | **40 requirements** | All v1+v1.5 requirements covered ✓

| # | Phase | Goal | Requirements | Success Criteria |
|---|-------|------|--------------|------------------|
| 0 | 已完成的基础设施 | i18n 架构 + 核心状态栏汉化 | ARCH-01~06, SBR-01~04, CBR-01~03, TBR-01~03 | ✓ 已交付 |
| 1 | About 页面汉化 | 最大的翻译量（~300 字符串） | ABOUT-01~06 | about 页面全中文 |
| 2 | Session Manager 汉化 | 会话管理界面翻译 | SESS-01~07 | 会话管理全中文 |
| 3 | Configuration 汉化 | 首次运行向导和设置翻译 | CONF-01~05 | 配置向导全中文 |
| 4 | Layout Manager 汉化 | 布局管理界面翻译 | LMGR-01~06 | 布局管理全中文 |
| 5 | Plugin Manager 汉化 | 插件管理界面翻译 | PMGR-01~04 | 插件管理全中文 |
| 6 | Share 汉化 | 会话分享界面翻译 | SHAR-01~04 | 分享界面全中文 |
| 7 | 剩余插件汉化 | 多选、文件浏览、链接翻译 | MSEL-01~02, STRD-01~03, LINK-01 | 所有插件全中文 |

---

## Phase 0: 基础设施 + 核心状态栏 ✓

**Status:** ✓ Complete
**Goal:** 搭建 i18n 架构，完成 3 个核心插件汉化

### Success Criteria
1. ✓ `zellij-i18n` crate 编译零依赖
2. ✓ `language "zh-CN"` 配置正确解析
3. ✓ ModeInfo.language 通过 protobuf 传递到 WASM 插件
4. ✓ status-bar/compact-bar/tab-bar 全部显示中文
5. ✓ 修复 status-bar update() 未从 ModeInfo 同步 language 的 Bug

### Key Fixes Applied
- **Bug fix**: status-bar `update()` 新增从 `mode_info.language` 更新 `self.language`
- **Bug fix**: tab-bar 引入 zellij-i18n，翻译 FULLSCREEN/SYNC/Enter name
- **New keys**: TbFullscreen, TbSync, TbEnterName

---

## Phase 1: About 页面汉化

**Status:** Pending
**Goal:** about 插件全部 ~300 个字符串汉化

### Why This Phase First
about 插件包含 release notes、tips、帮助文本，是用户最常看到的内容之一。字符串量最大但多为静态内容。

### Tasks
1. 为 about 插件添加 zellij-i18n 依赖
2. 提取 main.rs、pages.rs、tips.rs 中所有硬编码字符串
3. 在 TranslationKey 中新增 about 相关变体（约 300 个）
4. 编写英文和中文翻译
5. 替换源码中的硬编码字符串
6. 编译验证

### Success Criteria
1. about 页面所有标题、段落、帮助文本显示中文
2. release notes 标题翻译
3. tips 内容翻译
4. 编译零错误零警告

---

## Phase 2: Session Manager 汉化

**Status:** Pending
**Goal:** 会话管理界面 ~150 个字符串汉化

### Tasks
1. 为 session-manager 添加 zellij-i18n 依赖
2. 提取 main.rs、resurrectable_sessions.rs、ui/components.rs 等文件字符串
3. 新增 TranslationKey 变体
4. 编写翻译
5. 替换源码字符串

### Success Criteria
1. 会话列表、搜索、创建会话全中文
2. 错误消息中文
3. 操作按钮（Attach/Resurrect/Kill/Rename）中文
4. 欢迎屏幕中文

---

## Phase 3: Configuration 汉化

**Status:** Pending
**Goal:** 首次运行向导和配置界面 ~80 个字符串汉化

### Tasks
1. 为 configuration 添加 zellij-i18n 依赖
2. 提取 presets_screen.rs、rebind_leaders_screen.rs、ui_components.rs 字符串
3. 新增 TranslationKey 变体
4. 编写翻译
5. 替换源码字符串

### Success Criteria
1. 首次运行向导全中文
2. 模式选择界面中文
3. 按键重绑定界面中文
4. 配置应用成功/失败消息中文

---

## Phase 4: Layout Manager 汉化

**Status:** Pending
**Goal:** 布局管理界面 ~80 个字符串汉化

### Success Criteria
1. 布局列表和详情视图中文
2. 导入布局界面中文
3. 从当前会话创建布局中文
4. 错误消息中文

---

## Phase 5: Plugin Manager 汉化

**Status:** Pending
**Goal:** 插件管理界面 ~40 个字符串汉化

### Success Criteria
1. 插件列表和搜索中文
2. 加载插件界面中文
3. 配置编辑中文

---

## Phase 6: Share 汉化

**Status:** Pending
**Goal:** 会话分享界面 ~60 个字符串汉化

### Success Criteria
1. 分享主界面中文
2. Token 管理 中文
3. Web 服务器状态中文

---

## Phase 7: 剩余小插件汉化

**Status:** Pending
**Goal:** 多选、文件浏览、链接插件 ~28 个字符串汉化

### Success Criteria
1. multiple-select 操作提示中文
2. strider 文件浏览提示中文
3. link 浏览提示中文

---
*Roadmap created: 2026-04-04*
