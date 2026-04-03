# Zellij i18n 国际化补丁

为 [Zellij](https://github.com/zellij-org/zellij) 终端复用器添加国际化(i18n)支持。

## 功能

- 完整的 i18n 架构：共享 `zellij-i18n` crate
- 支持英文（默认）和简体中文
- 通过配置文件切换语言：`language "zh-CN"`
- WASM 插件兼容

## 使用方法

1. 克隆此仓库并应用 patch 到 zellij 源码：
```bash
git clone https://github.com/zellij-org/zellij.git
cd zellij
git am < /path/to/0001-feat-i18n.patch
```

2. 在配置文件 `config.kdl` 中设置语言：
```
language "zh-CN"
```

## 架构

```
用户配置 (config.kdl)
  └─ language "zh-CN"
       │
       ▼
Options.language → ModeInfo.language → zellij-i18n crate (t() 函数)
       │
       ▼
default-plugins (status-bar, compact-bar, tab-bar)
```

## 支持的语言

| 语言 | 代码 |
|------|------|
| English (默认) | `en` |
| 简体中文 | `zh-CN` |

## 文件清单

- `zellij-i18n/` — i18n crate（Language enum, TranslationKey, t() 查找函数）
- `0001-feat-i18n.patch` — 可直接 `git am` 应用的补丁文件
