# Shadowmoon Pkg

> 命令行包管理器

给 Shadowmoon 应用家族用的 CLI。桌面上有 Store 点鼠标，终端里用这个敲命令。

## 命令

```bash
shadowmoon-pkg list       # 列出已安装
shadowmoon-pkg search <关键词>
shadowmoon-pkg info <应用> # 版本、依赖、清单
shadowmoon-pkg install <应用>
shadowmoon-pkg upgrade    # 有更新的全升
shadowmoon-pkg remove <应用>
shadowmoon-pkg updates    # 只检查哪些有新版
```

应用清单的唯一来源是仓库根目录的 `registry/apps.json`，CLI 与 Store 读的是同一份。

## 技术栈

- **语言**：Rust
- **包核心**：`packages/pkgcore`（清单解析、依赖校验、安装事务）

## 开发

```bash
cargo build            # 编译
cargo run -- list      # 直接跑
cargo test             # 测试
```

## 许可

[MIT](LICENSE)
