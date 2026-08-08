# Codex Unified

**One Codex. Official models, custom models, one environment.**

A personal fork of [OpenAI Codex](https://github.com/openai/codex) (baseline `rust-v0.146.0-alpha.9.2`) that unifies GPT and third-party models (DeepSeek V4 Flash) into a single Codex environment.

![Codex Unified](docs/screenshot.png)

<details open>
<summary><b>🌐 English</b></summary>

## Before vs now

| | Before (fragmented) | Now (unified) |
|---|---|---|
| Context / history | Each model keeps its own conversation; no shared history | One hybrid JSONL per thread, projected per provider — switch models and keep talking |
| Cross-calling | Models cannot call each other as subagents or hand off conversations | GPT can spawn DeepSeek subagents; DeepSeek can use OpenAI-hosted tools |
| Tools / environment | Third-party models miss official tools, connectors, skills | DeepSeek shares the same skills, plugins, MCP/connector tools, files, memory, thread list |
| Remote | Remote sessions are split per model | Remote control drives DeepSeek conversations too, from your phone or other devices |
| Experience | Separate entries, separate workflows | One app, one sidebar, one continuous workflow |

## What's different

- **Coexistence** — GPT and DeepSeek live side by side, switchable per thread.
- **Cross-calling** — GPT ⇄ DeepSeek as subagents or conversation handoffs; each side bills to its own account/key.
- **Shared resources** — same skills, plugins, MCP servers, connectors, filesystem, memory, and thread list.
- **App untouched** — the app bundle is never modified; only the app-server binary is replaced via `CODEX_CLI_PATH`.

## Build & run

```sh
cd codex-rs
cargo build -p codex-app-server --profile dev-small   # fast iteration
cargo build --release -p codex-app-server             # release (~15 min)
```

DeepSeek API key lives in macOS Keychain (`codex-deepseek-api-key`). After login, just open the Codex app (the LaunchAgent sets env), or run `scripts/launch-codex-with-custom-cli.command`.

Details: [DEEPSEEK_SUBAGENT.md](DEEPSEEK_SUBAGENT.md)

## Credits

Based on [OpenAI Codex](https://github.com/openai/codex) (Apache-2.0).

</details>

<details>
<summary><b>🌐 中文版</b></summary>

# Codex Unified

**一个 Codex。官方模型、自定义模型、同一套环境。**

基于 [OpenAI Codex](https://github.com/openai/codex) 的个人分支（基线 `rust-v0.146.0-alpha.9.2`）：把 GPT 和第三方模型（DeepSeek V4 Flash）统一进同一个 Codex 环境。

## 之前 vs 现在

| | 之前（割裂） | 现在（统一） |
|---|---|---|
| 上下文 / 历史 | 各模型各的对话，不共享历史 | 每线程一份混合 JSONL，按 provider 投影——切换模型接着聊 |
| 互相调用 | 不能互相作为子代理 / 对话接力 | GPT 可派 DeepSeek 子代理；DeepSeek 也能用 OpenAI 托管工具 |
| 工具 / 环境 | 第三方模型用不上官方工具、连接器、skills | DeepSeek 共享同一套 skills、插件、MCP/连接器、文件、记忆、线程列表 |
| 远程 | 远程会话按模型割裂 | 远程控制也能驱动 DeepSeek 会话，手机/其他设备可用 |
| 体验 | 多个入口、多个工作流 | 一个 App、一个侧边栏、一条连续工作流 |

## 和上游的区别

- **共存**：GPT 与 DeepSeek 同在一个 App、一个侧边栏，按线程自由切换。
- **互相调用**：GPT ⇄ DeepSeek 可作子代理或对话接力；两边各自走自己的账户/key 计费。
- **共享资源**：skills、插件、MCP 服务、连接器、文件系统、记忆、线程列表完全共享。
- **App 不动**：不修改 App 包体，只通过 `CODEX_CLI_PATH` 替换 app-server 二进制。

## 构建与运行

```sh
cd codex-rs
cargo build -p codex-app-server --profile dev-small   # 快速迭代
cargo build --release -p codex-app-server             # 发布（约 15 分钟）
```

DeepSeek key 存在 macOS Keychain（`codex-deepseek-api-key`）。登录后直接点 App 图标即可（LaunchAgent 已设环境变量），或用 `scripts/launch-codex-with-custom-cli.command`。

详见 [DEEPSEEK_SUBAGENT.md](DEEPSEEK_SUBAGENT.md)。

## 致谢

基于 [OpenAI Codex](https://github.com/openai/codex)（Apache-2.0）。

</details>
