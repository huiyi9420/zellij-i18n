# Requirements: Zellij i18n

**Defined:** 2026-04-04
**Core Value:** Zellij 的所有用户可见界面文本都能正确显示为用户配置的语言

## v1 Requirements — 核心插件汉化

### 架构基础 (ARCH)

- [x] **ARCH-01**: zellij-i18n crate 提供 Language enum、TranslationKey enum、t() 查找函数
- [x] **ARCH-02**: 英文翻译 (en.rs) 与所有源码硬编码字符串完全对应
- [x] **ARCH-03**: 简体中文翻译 (zh_cn.rs) 覆盖所有 TranslationKey
- [x] **ARCH-04**: KDL 配置解析 `language "zh-CN"` 写入 Options.language
- [x] **ARCH-05**: ModeInfo.language 通过 protobuf 正确传递到 WASM 插件
- [x] **ARCH-06**: 插件通过 mode_info.language 获取语言设置

### Status Bar (SBR)

- [x] **SBR-01**: 模式标签显示翻译文本（锁定/面板/标签页等）
- [x] **SBR-02**: 快捷键提示显示翻译文本（新建/关闭/重命名等）
- [x] **SBR-03**: 状态消息显示翻译文本（全屏/浮动面板/剪贴板等）
- [x] **SBR-04**: One-line UI 模式显示翻译文本

### Compact Bar (CBR)

- [x] **CBR-01**: 所有操作描述显示翻译文本
- [x] **CBR-02**: 工具提示状态显示翻译文本（正在搜索/正在重命名标签等）
- [x] **CBR-03**: 剪贴板提示显示翻译文本

### Tab Bar (TBR)

- [x] **TBR-01**: 全屏标签显示翻译文本 (全屏)
- [x] **TBR-02**: 同步标签显示翻译文本 (同步)
- [x] **TBR-03**: 重命名标签占位符显示翻译文本 (输入名称...)

## v1.5 Requirements — 剩余插件汉化

### About 页面 (ABOUT)

- [ ] **ABOUT-01**: "About Zellij" 标题和导航显示翻译文本
- [ ] **ABOUT-02**: 版本更新日志（release notes）标题翻译
- [ ] **ABOUT-03**: 功能描述段落翻译
- [ ] **ABOUT-04**: 帮助提示行翻译
- [ ] **ABOUT-05**: 提示（Tips）内容翻译
- [ ] **ABOUT-06**: 支持开发者提示翻译

### Session Manager (SESS)

- [ ] **SESS-01**: "Session Manager" 标题显示翻译文本
- [ ] **SESS-02**: 会话列表中的状态文本翻译（tabs/panes/clients 计数）
- [ ] **SESS-03**: 操作按钮翻译（Attach/Resurrect/Kill/Rename）
- [ ] **SESS-04**: 搜索提示和帮助文本翻译
- [ ] **SESS-05**: 欢迎屏幕翻译
- [ ] **SESS-06**: 新建会话 UI 翻译
- [ ] **SESS-07**: 错误消息翻译

### Configuration (CONF)

- [ ] **CONF-01**: "Configuration" 标题显示翻译文本
- [ ] **CONF-02**: 首次运行向导所有步骤翻译
- [ ] **CONF-03**: 预设选择界面翻译
- [ ] **CONF-04**: 按键重绑定界面翻译
- [ ] **CONF-05**: 模式行为设置翻译

### Layout Manager (LMGR)

- [ ] **LMGR-01**: "Layout Manager" 标题显示翻译文本
- [ ] **LMGR-02**: 布局列表和详情视图翻译
- [ ] **LMGR-03**: 导入布局界面翻译
- [ ] **LMGR-04**: 从当前会话创建布局翻译
- [ ] **LMGR-05**: 重命名布局翻译
- [ ] **LMGR-06**: 错误消息翻译

### Plugin Manager (PMGR)

- [ ] **PMGR-01**: "Plugin Manager" 标题显示翻译文本
- [ ] **PMGR-02**: 插件加载界面翻译
- [ ] **PMGR-03**: 插件配置编辑翻译
- [ ] **PMGR-04**: 搜索功能翻译

### Share (SHAR)

- [ ] **SHAR-01**: "Share Session" 标题显示翻译文本
- [ ] **SHAR-02**: Web 服务器状态翻译
- [ ] **SHAR-03**: Token 管理界面翻译
- [ ] **SHAR-04**: 分享状态和控制翻译

### Multiple Select (MSEL)

- [ ] **MSEL-01**: 多选操作提示翻译
- [ ] **MSEL-02**: 分组操作翻译

### Strider (STRD)

- [ ] **STRD-01**: 文件浏览帮助提示翻译
- [ ] **STRD-02**: 路径显示和搜索翻译
- [ ] **STRD-03**: 快捷操作翻译

### Link (LINK)

- [ ] **LINK-01**: 浏览提示翻译

## v2 Requirements

- **RUNTIME**: 运行时语言切换（不重启 Zellij）
- **MORE-LANG**: 支持更多语言（日文、韩文等）
- **RTL**: RTL 语言支持
- **CROWDIN**: 集成 Crowdin/Weblate 翻译平台
- **CONFIG-UI**: 在 Zellij 设置界面选择语言

## Out of Scope

| Feature | Reason |
|---------|--------|
| fixture-plugin-for-tests 翻译 | 测试用插件，无用户可见字符串 |
| 插件开发者 API 变更 | 不改变 zellij-tile 公共 API |
| 第三方插件翻译 | 超出默认插件范围 |
| 帮助文档翻译 | 文档不在 WASM 插件范围内 |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| ARCH-01~06 | Phase 0 | ✓ Complete |
| SBR-01~04 | Phase 0 | ✓ Complete |
| CBR-01~03 | Phase 0 | ✓ Complete |
| TBR-01~03 | Phase 0 | ✓ Complete |
| ABOUT-01~06 | Phase 1 | Pending |
| SESS-01~07 | Phase 2 | Pending |
| CONF-01~05 | Phase 3 | Pending |
| LMGR-01~06 | Phase 4 | Pending |
| PMGR-01~04 | Phase 5 | Pending |
| SHAR-01~04 | Phase 6 | Pending |
| MSEL-01~02 | Phase 7 | Pending |
| STRD-01~03 | Phase 7 | Pending |
| LINK-01 | Phase 7 | Pending |

**Coverage:**
- v1 requirements: 9 total → 9 mapped ✓
- v1.5 requirements: 31 total → 31 mapped ✓
- Total: 40 mapped, 0 unmapped ✓

---
*Requirements defined: 2026-04-04*
*Last updated: 2026-04-04 after initialization*
