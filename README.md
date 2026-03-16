# Clean Codex

`clean_codex` is both the repository name and the crate name of this project.

It is a Rust library crate that implements a stateless, single-session agent kernel based on the requirements in:

- `../youyou-agent/specs/0005_youyou_demand.md`
- `../youyou-agent/specs/0006_youyou_agent_design_claude.md`

The current repository focuses on a small but testable core:

- build-time registration for model providers, tools, skills, plugins, session storage, and memory storage
- a single active session slot
- multi-turn execution with streaming model events
- explicit `/skill_name` skill injection
- typed hook/plugin lifecycle
- tool dispatch with pre/post hook handling
- session ledger persistence and resume

## Project Layout

```text
src/
  api/            Public entry points: AgentBuilder, Agent, SessionHandle, RunningTurn
  application/    Turn orchestration, prompt building, hooks, tools, session service
  domain/         Core types, errors, ledger, hooks, config, events
  ports/          External traits for provider/tool/plugin/storage integration
  prompt/         Built-in prompt templates
  support/        In-memory adapters used by tests and examples
tests/            Integration tests for builder, prompt, session, and turn flows
```

## What Is Implemented

- `AgentBuilder` validation for duplicate names, missing models, and missing skill dependencies
- single-session lifecycle with reservation, commit, rollback, close, resume, and shutdown
- session event ledger as the source of truth
- durable-first persistence path for critical events:
  session/profile metadata, user messages, assistant messages, tool calls, tool results, and synthetic system messages
- typed plugin hooks for:
  `SessionStart`, `SessionEnd`, `TurnStart`, `TurnEnd`, `BeforeToolUse`, `AfterToolUse`
- request building with model capability guards for vision and tool use
- mutating vs non-mutating tool scheduling

## Quick Start

```bash
cargo test
```

The crate currently exposes in-memory adapters in `src/support/in_memory.rs`, which are useful for local tests and embedding demos.

## Naming

- Repository name: `clean_codex`
- Crate name: `clean_codex`
- Package manifest: `Cargo.toml`

## Notes

- This is a library crate, not a complete CLI or app server.
- The current implementation stabilizes the core execution path first.
- Full compaction execution and full memory extraction/checkpoint pipelines are not fully implemented yet.

## Code Origin And Attribution

This project **uses and adapts code, structure, and implementation patterns from `../codex/codex-rs`**.

The current codebase especially draws on ideas and adapted implementations from the Codex Rust code for:

- agent/session lifecycle organization
- hook and plugin dispatch patterns
- tool specification and request construction
- environment/prompt rendering structure
- streaming turn execution and tool loop orchestration

If you redistribute or continue developing this crate, you should keep the upstream attribution context and review the license and notices in `../codex/`.

## Related Files

- Chinese README: `README.zh.md`
- Crate manifest: `Cargo.toml`
- Main public exports: `src/lib.rs`
