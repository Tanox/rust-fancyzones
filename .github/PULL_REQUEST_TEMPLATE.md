## 变更说明

<!-- 用一两句话说明这个 PR 做了什么、为什么。 -->

## 关联 Issue

<!-- 例如：fixes #12，或 closes #34。没有就删掉这行。 -->

## 改动类型

- [ ] 缺陷修复
- [ ] 新功能
- [ ] 文档
- [ ] 其他（请说明）

## 验证方式

<!-- 说明怎么验证改动是有效的：构建命令、CLI 输出、截图等。 -->

## 自检清单

- [ ] `cargo fmt --all -- --check` 通过
- [ ] `cargo clippy --offline --locked --all-targets -- -D warnings` 零 warning
- [ ] `cargo test --offline --locked` 全部通过
- [ ] `cargo check --offline` 零 error、零 warning
- [ ] `cargo build --release --offline` 通过
- [ ] 涉及配置写入时，已在 `RUST_FANCYZONES_CONFIG_DIR` 指向的临时目录里验证，未碰真实配置
- [ ] 涉及界面改动时，已附截图
- [ ] 遵守了 [`AGENTS.md`](../AGENTS.md) 的硬约束
