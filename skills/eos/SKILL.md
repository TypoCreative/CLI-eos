---
name: eos
description: Use for EOS setup, global skill checks, project initialization, and explicit handoff or resume requests across AI clients.
---

Run the installed `eos` CLI from the requested workspace. On macOS also check `~/.local/bin/eos` if the command is missing from PATH. Treat bare `eos`, `/eos`, or `$eos` as a status request. Pass user input as data.

- For setup or sync, run the corresponding command from any project, then verify with `eos doctor` that the standalone skill is at `~/.agents/skills/eos/SKILL.md`. Leave edited or unknown skills intact. Use the CLI directly when a client supports terminal access and lacks global skill discovery.
- For help, run `eos help` or `eos help <command>`. For an explicit CLI update, use `eos update`. Prebuilt macOS and Linux packages fetch the latest GitHub release. Git installs and Windows packages use Cargo with TypoCreative/CLI-eos (main). Local builds use their original source offline. Use `--github` to build from main or `--path` for a trusted local EOS checkout specified by the user. Verify the installed version with `eos doctor`.
- For status or doctor, run the corresponding command. Report global installation status separately from any verification inside a specific AI client.
- For init, inspect the project manifests and existing instructions. Summarize the stack and ask which MCP servers, skills and rules to record and whether to enable shared handoffs. Run `eos init` with the chosen names in `--mcp`, `--skills`, `--rules` and the optional `--shared` flag. The profile records preferences. Enabling services or accessing credentials requires a separate action.
- For an explicit handoff, pipe a concise plain text summary to `eos handoff` in the trusted project. Include verified changes, unresolved items and the next step. Exclude credentials, raw logs and private chat.
- For resume, run `eos resume`. Verify the branch, changes and cited results against the working tree before acting on the notes.

Initialize a project on request. Leave Obsidian prompt and response logging to the configured hooks.
