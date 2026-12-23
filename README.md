# Blood Kea

A terminal chat client for a running local Cant daemon. It's a Blood experiment, not a replacement for the Rust workbench. It uses the same local human identity as Kea. **Enter in the composer posts a real room message.**

```sh
blood pkg fetch                # first checkout
./extensions/build.sh          # first build and after guest/SDK/runtime changes
blood build --release -o blood_kea
./blood_kea                    # browse channels (also: ./blood_kea attach)
./blood_kea attach blood-kea   # open by name or ID
```

Building on Linux needs Blood 0.0.19, `wasm-ld` and a current Rust toolchain. Wasmi and the Usage guest are linked into the executable; only `blood_kea` needs installing. After bootstrap, `blood run -- attach blood-kea` rebuilds the client and runs it. The socket comes from `CANT_SOCKET`, then `$XDG_RUNTIME_DIR/cant.sock`, then the temporary directory's `cant-<uid>.sock`.

The channel list docks at 100 columns and opens full-screen in narrower panes. `c` focuses it and refreshes the list. Move with `j`/`k` or ↑/↓, `/` filters by name or ID, `r` refreshes, and `Enter` opens the selection. `Esc` clears the filter, then returns to the conversation. The highlight is only a selection: `●` marks the open room, `✎` marks an unsent draft. Each room keeps its own draft and reading position for this session.

Blue counts start from Cant's unread totals. Following the latest messages clears them locally for this session, without changing what other clients see. Scroll up to pause; the header counts new messages until you catch up with `t`. A rotating lavender circle marks a room with an agent starting or running. Agent status refreshes every two seconds while the channel list is visible; message counts come from live events.

| In the room | Action |
| --- | --- |
| `c` | Browse channels |
| `,` | Configure room, prompts, skills, agents, or extensions |
| `u` | Open Usage (bundled, enabled by default) |
| `Tab` | Toggle between the two most recently visited rooms |
| `[` / `]` | Previous / next channel alphabetically |
| `i` | Write or resume a draft |
| `Enter` / `Alt+Enter` | Send / insert a newline while writing |
| `Esc` | Return to reading, keeping the draft in memory |
| `↑` `↓` / `k` `j` / `PgUp` `PgDn` | Move by wrapped line / message / page |
| `g` / `t` | Oldest loaded row / follow latest |
| `q` in read mode / `Ctrl+C` | Detach; unsent drafts are not saved to disk |

In Config, scroll long sections with the mouse wheel or `PgUp`/`PgDn`. Navigation and help stay visible. `j`/`k` moves the selection back into view.

**Quota rollover:** Press `,` then `4` for Agents. `j`/`k` selects Main agents (stewards and peers) or Small agents (`llm/ask` and `llm/map`). `Enter` edits, `Tab` cycles drivers and Off, `Enter` saves, `Esc` cancels, and `r` reloads. Small agents support `agy` and `pi`; leave the model blank for the driver default or enter a full `provider/model` ID for Pi. Main agents also support `codex` and require a model.

Each backup applies across rooms. Saving edits only the selected backup (`sessions.fallback` or `llm.fallbackDriver` and `llm.fallbackModel`) in Cant's config (`CANT_CONFIG`, otherwise `$XDG_CONFIG_HOME/cant/config.json` or `~/.config/cant/config.json`). It doesn't change primary models or context rotation.

Bracketed paste inserts text without submitting it. On a disconnect the client keeps your draft and retries the connection, never a send. If delivery was unconfirmed, check the stream before pressing Enter again.

**Try it beside Rust Kea:** open `kea attach blood-kea` in another terminal. Send a short line from Blood, reply in Rust, then scroll up in Blood while another message arrives. `t` should bring you back to the conversation.

Posted messages render as Markdown. Headings, emphasis, task lists, quotes and alerts use Kea's Frappé palette. Named links get numbered destinations at the end of each message. Tables switch to labeled records on narrow terminals. Fenced code keeps its indentation and language label, without syntax highlighting or folding. The editor and the text sent to Cant stay literal.

Scope: the latest 80 posted messages in the active room, fetched afresh on switch. No token-by-token previews, automatic steward startup, agent controls, REPL, or room management. Use Rust Kea for those.

`blood check && blood test && blood lint *.blood` checks the app. See [REPORT.md](REPORT.md) for the experiment and trade-offs.

## Usage and extensions

In a room press `u`, then `1` Overview, `2` Models or `3` Sessions. `t` cycles 14 days / 12 weeks / 24 hours (UTC); `m` cycles tokens, turns and reported cost. `g` groups Overview by harness or model. `r` refreshes, `PgUp`/`PgDn` or the wheel scroll, and `Esc` returns. In Sessions, `j`/`k` selects an agent and `Enter` opens its room.

**Remaining** shows the percentage left in each provider window and the time to reset. Opening Usage or pressing `r` runs two independent, time-limited checks on background workers. These can contact the providers through the installed CLIs on `PATH`; Kea does not send a model prompt or read credential files. Resizing or changing tabs does not probe again.

- **Codex:** `codex app-server` → `account/rateLimits/read`. If unavailable, a **cached** reading can come from recent local rollouts (at most 24 hours old, unexpired windows only).
- **Antigravity:** `agy usage --json` reports remaining quota by model group and window.
- **Claude Code:** [status line data](https://code.claude.com/docs/en/statusline) is opt-in. To try it for one Claude session without editing settings, start it with:

  ```sh
  claude --settings '{"statusLine":{"type":"command","command":"blood-kea claude-statusline"}}'
  ```

  After a normal reply on a supported plan, press `r` in Usage. The command prints a status line and saves only remaining percentages and timestamps in `~/.cache/blood-kea/claude-quota.json` (0600). These readings are **cached**, not live queries. With an existing status line, pass the same JSON to `blood-kea claude-statusline >/dev/null` from your script instead of replacing it.

History is a **partial local sample**, not a billing report. Kea reads bounded tails of recent JSONL logs for Pi, Cant Pi, Antigravity, Claude Code (`~/.claude/projects`) and Codex (`~/.codex/sessions`). Missing prices stay unknown. Cant's live context gauges show current occupancy, not historical spend. Quota replies, logs and session data stay outside Wasm.

Press `,` then `5` to inspect the bundled [Wasm extension](extensions/README.md). `Space` toggles it for all rooms; `r` rereads preferences and reloads the embedded module. The setting lives in `$XDG_CONFIG_HOME/blood-kea/extensions.json` (default `~/.config/blood-kea/extensions.json`), not Cant's config. Disabled Usage doesn't register `u` or start history reads or quota probes.
