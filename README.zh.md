# Clean Codex

`clean_codex` 现在同时是这个项目的仓库名和 crate 名。

它是一个 Rust library crate，用来实现基于以下规格的无状态、单会话 Agent 内核：

- `../youyou-agent/specs/0005_youyou_demand.md`
- `../youyou-agent/specs/0006_youyou_agent_design_claude.md`

当前仓库优先落地一套可测试、可扩展的最小核心能力：

- 构建期注册 model provider、tool、skill、plugin、session storage、memory storage
- 单活 session 槽位
- 支持流式事件的多轮对话执行
- 显式 `/skill_name` 技能注入
- typed hook/plugin 生命周期
- 带前后置 hook 的 tool 调度
- 基于 session ledger 的持久化与恢复

## 目录结构

```text
src/
  api/            对外入口：AgentBuilder、Agent、SessionHandle、RunningTurn
  application/    Turn 编排、prompt 构建、hook、tool、session service
  domain/         核心类型、错误、ledger、hook、配置、事件
  ports/          Provider/Tool/Plugin/Storage 等外部抽象
  prompt/         内置 prompt 模板
  support/        供测试和示例使用的内存版适配器
tests/            builder、prompt、session、turn 主链路集成测试
```

## 当前已实现内容

- `AgentBuilder` 的关键校验：
  重名注册、默认模型不存在、skill 依赖的 tool 缺失
- 单会话生命周期：
  reservation、commit、rollback、close、resume、shutdown
- 以 session event ledger 作为事实源
- 关键事件统一走“先持久化，再更新内存投影”的写入路径：
  session/profile metadata、user message、assistant message、tool call、tool result、synthetic system message
- typed plugin hook：
  `SessionStart`、`SessionEnd`、`TurnStart`、`TurnEnd`、`BeforeToolUse`、`AfterToolUse`
- request 构建时做模型能力预检：
  vision / tool use
- mutating 与 non-mutating tool 的不同调度策略

## 快速使用

```bash
cargo test
```

当前 crate 在 `src/support/in_memory.rs` 中提供了内存版适配器，适合做本地测试、嵌入式 demo 和协议验证。

## 命名说明

- 仓库名：`clean_codex`
- crate 名：`clean_codex`
- 包清单：`Cargo.toml`

## 说明

- 这是一个库，不是完整的 CLI 或 app server。
- 当前实现优先稳定主链路和协议边界。
- `compact` 的完整执行链路，以及 memory extract/checkpoint 的完整流水线，目前还没有全部实现完。

## 代码来源与致谢

本项目**明确使用并改造了 `../codex/codex-rs` 中的代码、结构和实现思路**。

当前代码尤其参考并吸收了 Codex Rust 实现中的以下部分：

- agent / session 生命周期组织方式
- hook / plugin 分发模式
- tool spec 与 request 构建方式
- environment / prompt 的渲染结构
- 流式 turn 执行与 tool loop 编排方式

如果你要继续分发、修改或扩展这个 crate，建议保留这部分上游来源说明，并同时检查 `../codex/` 中的 license 与 notices。

## 相关文件

- English README：`README.md`
- Crate 清单：`Cargo.toml`
- 公共导出入口：`src/lib.rs`
