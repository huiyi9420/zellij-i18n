# Zellij i18n 变更日志

所有重大变更、遇到的弯路、解决方案、都会在这里记录，便于社区了解每一步做了经历了哪些坑。

---

## v0.1.0 — 初始架构搭建 (2026-04-03)

### 目标
搭建 zellij-i18n crate 基础架构，实现英文和简体中文翻译

### 做了什么
- 创建 `zellij-i18n` crate：Language enum (En, ZhCn), TranslationKey enum (~130 variants), t() 函数
- 编写英文翻译 `en.rs`（穷举 match，130 个 key）
- 编写简体中文翻译 `zh_cn.rs`（130 个 key）
- 修改上游 Zellij 代码：
  - `zellij-utils/src/input/options.rs`: Options.language
  - `zellij-utils/src/kdl/mod.rs`: KDL 解析 language
  - `zellij-utils/src/data.rs`: ModeInfo.language
  - `zellij-utils/src/plugin_api/event.proto`: protobuf language 字段
  - `zellij-utils/src/plugin_api/event.rs`: 序列化/反序列化 language
  - `zellij-server/src/screen.rs`: 设置 mode_info.language
  - `default-plugins/status-bar/Cargo.toml`: 添加 zellij-i18n 依赖
  - `default-plugins/compact-bar/Cargo.toml`: 添加 zellij-i18n 依赖
  - `default-plugins/tab-bar/Cargo.toml`: 添加 zellij-i18n 依赖

### 走的弯路
**弯路 #1: 不了解 Zellij 插件加载机制**

最初以为 WASM 插件的 `load(configuration)` BTreeMap 会包含全局配置的 `language`。实际上 `configuration` 只包含 layout KDL 中定义的 per-plugin 配置项。全局 `Options.language` 从未被注入到任何插件的 BTreeMap。

**教训:** Zellij 插件获取全局设置的唯一途径是通过 `Event::ModeUpdate` 中的 `ModeInfo`，不是 `load()` 的 configuration 参数。

---

## v0.2.0 — 核心 Bug 修复 (2026-04-04)

### 目标
修复中文翻译不显示的问题

### 走的弯路
**弯路 #2: status-bar load() 读取 language 永远失败**

`status-bar/src/main.rs` 第 205-208 行:
```rust
self.language = configuration
    .get("language")
    .and_then(|l| Language::from_code(l))
    .unwrap_or_default();
```

由于弯路 #1，`configuration` BTreeMap 从不包含 "language" 键，所以 `self.language` 永远是 `Language::En`（默认值）。

**修复方案 A（未采用）：在服务端注入 language 到插件 BTreeMap）**
需要修改 zellij-server 的插件加载管线，在创建 PluginConfig 时注入全局 language。侵入性较大，需要在多个文件中添加注入逻辑。

**修复方案 B（已采用：从 ModeInfo.language 读取）**

在 status-bar 的 `update()` 中，当收到 `Event::ModeUpdate` 时，从 `mode_info.language` 同步 `self.language`：

```rust
Event::ModeUpdate(mut mode_info) => {
    // ... 现有逻辑 ...
    self.mode_info = mode_info;
    // ↓ 新增：从 ModeInfo 同步语言设置
    if let Some(lang) = &self.mode_info.language {
        self.language = Language::from_code(lang).unwrap_or_default();
    }
    self.base_mode_is_locked = ...;
},
```

**为什么方案 B 更好：**
1. 只修改 status-bar 一个文件，2. 不需要修改服务端插件加载逻辑
3. ModeInfo.language 已经通过 protobuf 正确传递
4. compact-bar 和 first_line.rs 已经直接从 mode_info 读取 language，证明链路可用

---

**弯路 #3: tab-bar 缺少 i18n**

tab-bar 完全没有引入 zellij-i18n。硬编码字符串 `" Zellij "`, `"(FULLSCREEN)"`, `"(SYNC)"`, `"Enter name..."` 全部显示英文。

**修复：**
1. 在 Cargo.toml 中已有 zellij-i18n 依赖（之前就加了但没使用）
2. 引入 `use zellij_i18n::{Language, TranslationKey as K, t}`
3. 从 `self.mode_info.language` 提取语言
4. 新增 TranslationKey: `TbFullscreen`, `TbSync`, `TbEnterName`
5. 替换所有硬编码字符串

**弯路 #4: 变量名 `t` 与函数 `t()` 冲突**

tab-bar `main.rs` 中 `for t in &mut self.tabs` 的循环变量 `t` 遮蔽了 `zellij_i18n::t` 函数。

```rust
tabname = t(lang, K::TbEnterName).to_string(); // ❌ 编译错误
```

**修复:** 使用完整路径 `zellij_i18n::t(lang, K::TbEnterName)`

---

**弯路 #5: dev 构建二进制被 macOS kill**

使用 `cargo xtask build`（dev-opt profile）编译的二进制约 1GB。macOS 的代码签名或内存保护机制直接 kill。

**修复:** 
1. 使用 `cargo build --release` 编译，二进制缩至 39MB
2. WASM 插件也需要 `--release --target wasm32-wasip1` 编译
3. 注意：xtask 的 `move_plugin_to_assets` 只在 release 模式执行！dev 模式需要手动复制 WASM 到 assets 目录
4. 复制后需 `touch zellij-utils/src/lib.rs` 触发重编译（因为 WASM 通过 `include_bytes!` 嵌入）

**弯路 #6: macOS 缓存了"有问题"的二进制**

替换二进制后仍然被 kill。`codesign` 显示有效但 macOS 缓存了之前的 kill 记忆。

**修复:** `rm` 旧二进制后重新 `cp` 新二进制，问题解决。

---

## v0.3.0 — CI/CDG 搭建 (2026-04-04)

### 做了什么
- 创建 `.github/workflows/ci.yml`（6 Job PR 验证）
- 创建 `.github/workflows/integration.yml`（定期完整集成测试）
- 推送到 `huiyi9420/zellij-i18n` 仓库

### 架构决策
- 双仓库 checkout：本仓库 + zellij-org/zellij
- `git apply` 代替 `git am`（patch 是 diff 格式）
- Rust 1.92.0 + wasm32-wasip1 + protoc 25.x
- Swatinem/rust-cache@v2 缓存 cargo 依赖

---

## 当前状态

- [x] Phase 0: 基础设施 + 核心状态栏汉化 ✓
- [ ] Phase 1: About 页面汉化
- [ ] Phase 2: Session Manager 汉化
- [ ] Phase 3: Configuration 汉化
- [ ] Phase 4: Layout Manager 汉化
- [ ] Phase 5: Plugin Manager 汉化
- [ ] Phase 6: Share 汉化
- [ ] Phase 7: 剩余小插件汉化
