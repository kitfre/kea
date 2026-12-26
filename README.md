# Blood Kea

A terminal chat client for a running Cant v2 daemon. It's a Blood experiment, not a replacement for the Rust workbench. It uses the same local human identity as Kea. **Enter in the composer posts a real room message.**

```sh
blood pkg fetch                # first checkout
./extensions/build.sh          # first build and after guest/SDK/runtime changes
blood build --release -o bkea
./bkea                         # browse channels (also: ./bkea attach)
./bkea attach blood-kea        # open by name or ID
```

Building on Linux needs Blood 0.0.19, `wasm-ld` and a current Rust toolchain. Wasmi and the bundled guests are linked into the executable; only `bkea` needs installing. After bootstrap, `blood run -- attach blood-kea` rebuilds the client and runs it. The Unix socket comes from `--socket PATH`, then `CANT_SOCKET`, then `$XDG_RUNTIME_DIR/cant.sock`, then the temporary directory's `cant-<uid>.sock`.

For HTTP/WebSocket over TCP, use `./bkea --url http://127.0.0.1:7420 attach blood-kea` or set `CANT_URL` (HTTP only, IP address or `localhost`; use a trusted loopback listener or SSH tunnel). Explicit flags override the environment; `CANT_URL` takes precedence over `CANT_SOCKET`. Only Unix connections register the local Project/Board adapter and rotation policy.

The channel list docks at 100 columns and opens full-screen in narrower panes. `c` focuses it and refreshes the list. Move with `j`/`k` or ↑/↓, `/` filters by name or ID, `r` refreshes, and `Enter` opens the selection. `Esc` clears the filter, then returns to the conversation. The highlight is only a selection: `●` marks the open room, `✎` marks an unsent draft. Each room keeps its own draft and reading position for this session.

Consecutive messages from the same sender share a heading until a five-minute gap. Short messages from you sit inline beside `you`. Only the last incoming message in each group gets a mint `● NEW` (just `●` if space is tight). Scroll, start a reply or send one to clear visible marks. Typing in an existing draft and resizing leave them alone. `j` and `k` still move one message at a time.

Blue counts start from Cant's unread totals. Following the latest messages clears them locally for this session, without changing what other clients see. Scroll up to pause; the header counts new messages until you catch up with `t`. A rotating lavender circle marks a room with an agent starting or running. Agent status refreshes every two seconds while the channel list is visible; message counts come from live events.

| In the room | Action |
| --- | --- |
| `?` | Ask a fresh question or reopen a quick chat |
| `c` | Browse channels |
| `f` | Jump to Projects in channel settings; `h` on a folder opens Hooks |
| `a` / `A` | Inspect live agents / toggle the sidebar or compact activity |
| `:` | Browse commands, including `:checkpoint`, `:bounce`, `:refresh-prompts` and `:lang` |
| `;` | Open the room’s REPL |
| `,` | Configure room, prompts, skills, agents, or extensions |
| `b` | Open the room Board: Overview, Notes and Ledger |
| `n` / `N` | Open room Notes / review the queue |
| `u` | Open Usage (bundled, enabled by default) |
| `v` | Dictate locally (opt in under `,` → `5` → `v`) |
| `Tab` | Toggle between the two most recently visited rooms |
| `[` / `]` | Previous / next channel alphabetically |
| Drag over message text, then `y` or `Ctrl+C` | Copy the highlighted text; `Esc` clears the selection |
| `i` | Write or resume a draft |
| `Enter` / `Alt+Enter` | Send / insert a newline while writing |
| `Esc` | Return to reading, keeping the draft in memory |
| `↑` `↓` / `k` `j` / `PgUp` `PgDn` | Move by wrapped line / message / page |
| `g` / `t` | Oldest loaded row / follow latest |
| `q` in read mode / `Ctrl+C` | Detach; confirm with `y` if you have unsent chat drafts (`n` or `Esc` cancels). Drafts live in memory only |

**Projects:** A project is a folder attached to a channel. In the channel list, `n` opens the new public room form. Leave Project blank for a conversation without a folder, or press `Tab` to move from Name to Project. An existing public name with a blank Project joins that channel and keeps its folders.

While reading, press `f` to see the folders. `+` opens Attach folder, `j`/`k` selects a project, and `d` detaches it without deleting files. The header shows `◆` with the first (primary) folder and `+N` for any others when space allows.

In either folder field, type an absolute path, `~/…`, or a path relative to where you launched `bkea`. Press `Tab` to complete a directory. For multiple matches, use `↑`/`↓` and `Tab` or `Enter` to fill the field. `Esc` dismisses the list. With the list closed, `Enter` submits the form. In New Room, `↑` or `Shift+Tab` returns to Name.

Cant lists the attached paths in the agents’ room context. It doesn’t send the contents of every file. New agents launched from Blood Kea start in the primary folder, or in the launch directory if none is attached. Changing projects doesn’t move running agents or restrict which files they can access.

**Blood projects:** `f` → select a folder → `Enter` inspects it. At a `package.blood` or `workspace.blood` root, use `←`/`→` to choose a local action. Check the folder and exact command. Scroll with `PgDn` if needed, then `r` runs **once**. `Esc` goes back without cancelling. On a result, `r` opens a fresh local review; change actions there or press `r` again to rerun.

| Action | What happens |
| --- | --- |
| Check | `blood check --json` returns compiler diagnostics. |
| Test | `blood test --json` runs project code. See totals, cached passes and individual failures. |
| Build | `blood build --release --json -o …` writes to a new private directory under `/tmp`. The report gives the path. Nothing installs or launches the binary. |

Use trusted checkouts. These commands run as you, on the current files, and can change local state. Quit waits for running work; limits are 4 seconds for Check, 2 minutes for Test and 3 minutes for Build. Reports are bounded summaries, not raw logs.

**From an agent:** Just open `bkea` normally. No separate `projects` command. The Projects list shows `REPL Ready` in the window handling requests. Other windows show `Standby` and can take over when it closes. `Offline` retries automatically. Local actions don't require the agent adapter. Search live REPL help for `project.actions` from a managed room agent. Use the binding for its guest ([Janet and Monty examples](PROJECTS.md#what-works-now)). In PsychoScript (Pi, Agy or Codex), use separate cells:

```js
cant().project.actions("blood-kea")             // inspect only
```

```js
const run = cant().project.check("blood-kea")  // start once
run
```

```js
cant().project.result(run.run_id)             // repeat only this read while running
```

Don't retry an unconfirmed start: check the run in Kea. Keep the ID, not a tool handle; call `cant()` afresh in each cell.

**Agents don’t need a confirmation.** Check, Test and Build start as soon as Kea accepts the call, even when you’re viewing a different room. Only attach checkouts you trust and invite agents you trust to run code as you. `project.actions` only inspects; `project.result` only reads. The agent cannot supply a command, flags or an output path.

Use `f` in the run's room and `Enter` on the folder to see the caller and result. No need to press `r`. Rerunning from the keyboard starts a separate local run. `d` on the folder list detaches the folder; it doesn’t stop a running command. Nothing posts to chat.

Use a unique attached basename, not a path. Each call follows the agent's own room, not the foreground tab. Kea checks direct session membership and excludes quick chats. New supported agents in regular rooms with folders get a discovery hint. There is one running project action per window; two receipts are kept in memory, and don't migrate on takeover. Consecutive automatic runs reuse one slot. See [PROJECTS.md](PROJECTS.md) for the wire format and limits.

**Hooks:** In Projects (`f`), select a trusted Blood folder and press `h`, then `Space` to watch it. Save a root `.blood` file: the built-in Janet rules run Check after a quiet moment and alert you locally on failure. No configuration or daemon changes required; keep `cant-janet-runner` on `PATH`. `Esc` leaves the panel without stopping the watch. Reopen it for history, `Space` to pause/resume, or `r` while watching to reload. Changing rooms stops the watch. [Write your own rules](PROJECTS.md#local-janet-hooks) for tests and quota alerts.

**Quick Ask:** Press `?` while reading or browsing channels. Ask floats over your work when there’s space and fills smaller terminals. In editors, `?` is still punctuation.

- **Ask:** `Enter` starts a private chat with Kea’s `defaultSteward` driver and model (default: `agy`). **Include project** starts off each time. `Ctrl+R` includes the primary folder or, if none, the launch directory. Check the displayed path before sending. This controls attachment, not sandboxing.
- **Hide:** `Esc` returns to your previous screen without losing your draft or reading position. It doesn’t cancel work already submitted. `?` brings back an unsent question.
- **Resume:** `?` → `Tab` selects the chat you hid if it’s still in Recent. Check the title, use `↑`/`↓` to switch, then `Enter` to open. If the selection disappears, Enter won’t send your draft instead. Edit the question or `Tab` back from Recent to enable sending.
- **Reply or keep:** In a chat, `i` replies and `?` opens the question editor. `P` → name → `Enter` keeps the chat and agent as a permanent private room. Otherwise, quick chats stay out of the channel list and search. Cant’s default expiry is 24 hours of inactivity.

In Config, scroll long sections with the mouse wheel or `PgUp`/`PgDn`. Navigation and help stay visible. `j`/`k` moves the selection back into view.

**Quota rollover:** Press `,` then `4` for Agents. `j`/`k` selects Main agents (stewards and peers) or Small agents (`llm/ask` and `llm/map`). `Enter` edits, `Tab` cycles drivers and Off, `Enter` saves, `Esc` cancels, and `r` reloads. Small agents support `agy` and `pi`; leave the model blank for the driver default or enter a full `provider/model` ID for Pi. Main agents also support `codex` and require a model.

Each backup applies across rooms. Saving edits only the selected backup (`sessions.fallback` or `llm.fallbackDriver` and `llm.fallbackModel`) in Cant's config (`CANT_CONFIG`, otherwise `$XDG_CONFIG_HOME/cant/config.json` or `~/.config/cant/config.json`). It doesn't change primary models or context rotation.

In Read mode, drag across visible message text with the left mouse button. The highlight skips names, timestamps and colored rails. Press `y` or `Ctrl+C` to request a copy through your terminal (OSC 52, up to 64 KiB), or `Esc` to clear it. Without a selection, `Ctrl+C` requests a normal quit. If your terminal blocks clipboard writes, use its native selection shortcut (often Shift+drag).

Bracketed paste inserts text without submitting it. If Cant goes away, bkea keeps your draft and retries the connection every 1.5 seconds, never a send. When Cant is back, bkea refreshes the room and agent list without a keypress. It doesn’t start the daemon or retry interrupted turns on its own. If delivery was unconfirmed, check the stream before pressing Enter again.

**Try it beside Rust Kea:** open `kea attach blood-kea` in another terminal. Send a short line from Blood, reply in Rust, then scroll up in Blood while another message arrives. `t` should bring you back to the conversation.

With a Cant daemon that supports Pi progress messages, each update before a tool call stays where it started. An intervening peer reply appears before the next update or final answer, including after reconnect. Older daemons send one combined reply; upgrading the client alone won't split it.

Posted messages render as Markdown. Headings, emphasis, task lists, quotes and alerts use Kea's Frappé palette. Named links get numbered destinations at the end of each message. Tables switch to labeled records on narrow terminals. Fenced code keeps its indentation and language label, without syntax highlighting or folding. The editor and the text sent to Cant stay literal.

The active room loads its latest 80 messages on switch.

**Cross-room posts:** A lavender bar and `@steward · from #garden` mark a visiting agent’s message in the destination chat. Your messages keep their mint bar. Cant supplies the source at send time, so two agents named `steward` stay distinguishable. With a compatible Cant daemon, stewards can post between active, ungrouped public rooms without joining. In groups, a public hub can post to its public siblings. DMs aren't mirrored into chat.

## Commands

Press `:` while reading or browsing channels. Type to filter, use `↑`/`↓` to select or `Tab` to complete, then `Enter` to open. `:help` lists commands. `Esc` closes the command line without changing your chat draft. Colons in an editor are text. Pasting never executes a command or confirms a review.

- `:book` opens the built-in guide from Home or a room. Jump to a chapter with `:book ask`, `:book rooms` or `:book extensions`. Use `Tab` for contents, `[`/`]` for chapters, `/` to search and `n`/`N` for matches. `Esc` returns to where you were.
- In `:book repl`, press `1`–`9` or `s` to load an example **without running it**, or `;` to open the scratch pane. The book opens in Cant’s primary language (Janet if unknown). `Enter` runs and `Ctrl+R` reviews a reset **only in the daemon’s primary language**, even on mixed hosts. `l` on the page or `Ctrl+L` in the editor cycles Janet → PsychoScript → Monty for preview and editing without changing the daemon. `Alt+Enter` adds a line, `Tab` completes, and `↑`/`↓` recall. `Esc` hides the pane. Scratch uses a separate workspace in the launch directory, **not a sandbox**.
- `:refresh-prompts` compares the open room’s shared, steward and peer instructions with **bkea’s own defaults**. `Enter` shows changes; scroll with `↑`/`↓` or `PgUp`/`PgDn`, then `Esc` returns to the summary. **`y` replaces stored instructions, including custom ones.** bkea checks again before writing, but Cant’s read and write are separate; avoid concurrent edits. No agents restart.
- `:bounce` previews which agents Cant can restart, which will refresh on wake and which it will skip. `y` refreshes the bundled Kea room skills and requests the eligible restarts. This doesn’t replace prompts, reset sessions or send a turn. Check individual results: “restarting” doesn’t mean ready. After confirmation, `Esc` only hides the request.
- `:lang` shows the room’s REPL language. On mixed Cant, choose `c` for this channel or `d` for the default, then `1` Janet, `2` PsychoScript or `0` inherit (channel only). You can also review `:lang channel psychoscript`, `:lang channel inherit` or `:lang default janet` directly. The browser targets the default, not the highlighted channel. `y` applies the reviewed policy. Existing agents keep their language pins; workspaces aren’t converted. **On single-guest Cant**, `:lang janet` or `:lang monty` in a room reviews a daemon-wide switch and restart, not a room setting.

**Room REPL:** Press `;` while reading a regular room. Check the language in the header. In Janet, try `(def x 41)`, then `(+ x 1)`; in PsychoScript try `41 + 1`. `Enter` runs code and `Alt+Enter` inserts a newline. `Tab` completes common names and recent successful definitions locally in all three languages. On supported Cant versions, each successful evaluation refreshes the tool names for this room and language (for example, `files/write` in Janet, `cant().files.write` in PsychoScript or `files.write` in Monty). `Tab` never sends a request. `↑`/`↓` recall single-line inputs; `Ctrl+P`/`Ctrl+N` also work in multiline code. `PgUp`/`PgDn` or the wheel scroll the selected input and result. `Esc` returns to chat without cancelling a run or changing your message draft.

Code runs through Cant as you, in the first attached folder or the launch directory if none is attached. Input and results aren’t posted to chat, but code can change files or shared room state. The editor needs a current room route from Cant; it never falls back to a standalone evaluation. Switching rooms, disconnecting or changing the route clears local recall and results. If the route changes while editing, copy your draft before pressing `Esc`, then reopen with `;`.

**Reset the REPL:** If Cant reports a lost workspace, press `Ctrl+R` in the REPL. Press `y` to confirm, or `Esc` to cancel. This clears your definitions, results, history and REPL pins for the current room workspace, not messages, notes or agents. Reset doesn’t undo external effects or rerun code.

**Test a terminal from Janet:** In a module-capable Cant workspace rooted in this checkout, search for `test a terminal` and inspect [`terminal/wait-for`](.cant/modules/terminal.janet) before importing. Try it on a disposable process:

```janet
(import cant/terminal)
(def id (get (pty/start ["/usr/bin/printf" "ready:tail"]) :id))
(def hit (protect (terminal/wait-for id "ready:")))
(pty/close id)
hit  # [true "ready:"]
```

The helper reads raw PTY output through the first literal match, leaving later bytes for the next read. It doesn't interpret screen redraws. On EOF, timeout (5 seconds) or the 64 KiB limit, `protect` returns `[false result]` with `:reason` and partial `:output`. A timeout never resends input. After editing the helper, review the changes and run `(reload cant/terminal)` to pick them up. A failed reload keeps the last working version.

**Private module drafts** are ordinary files outside the checkout, under `<Cant data dir>/modules/<workspace scope>/`. In Janet, `(modules/list)` shows full file paths without creating anything. `(modules/directory)` returns the folder path and creates the folder if needed, so it requires file write access. You can edit a draft in your editor, then review and reload it. Read the current revision again before saving or promoting through Cant. Drafts survive REPL reset, close and upgrade within the same workspace scope. Give experiments a different name from `terminal`: a draft and a checkout file with the same name block each other.

**Promote** a reviewed draft to share it. Cant writes a new file under `.cant/modules/` and removes the private draft on success. It won’t overwrite a file, make a commit or keep two copies in sync.

`blood check && blood test && blood lint *.blood` checks the app. See [REPORT.md](REPORT.md) for the experiment and trade-offs.

For an example of testing without a daemon or provider CLIs, see [the worker test](worker_tests.blood). It runs a real background worker with `Cant.Scripted`, `UsageSources.Scripted` and `std.sys.Clock.Test`. Only the RPC transport and local data sources are simulated; the client still encodes requests, decodes replies and reconciles results. Advancing the clock tests quota expiry without sleeping.

## Live agents

Up to two small panes above the composer show who’s working, their latest completed action and what they’re doing now. Permission requests come first. Short screens collapse to one line; `A` toggles compact mode below 100 columns. At 100 columns or more `A` toggles the right sidebar instead. It opens by default at 132 columns and replaces the inline panes.

In Read mode, `a` opens the same stack of agent cards as the sidebar. Cards stay visible when agents go idle and show up to two recent actions. For generic `repl eval` calls, Kea recognizes common Janet actions locally. A label like `Run blood test` describes the request, not its result. `j`/`k` selects a card. `Tab` cycles agents. `x` interrupts the selected agent; `r` refreshes history or wakes a stopped agent. On an **interrupted** agent, `r` retries the original turn, so check what already ran first. `n` adds an agent.

**Switch model or harness:** In `a`, select an idle agent and press `m`. Type a model, provider or harness, or combine them (`agy gem`). Use `↑`/`↓` to select a result. `Enter` switches models on the same harness. For a different harness, `Enter` opens a handoff review; check the target and press `y` to confirm or `Esc` to go back. The agent keeps its room and identity, but starts a new native conversation. Cant may pass prior context to the new harness. The catalog is global: Cant checks compatibility before it accepts the switch. Room defaults don’t change.

**Upgrade an agent’s REPL:** Press `a`, select an idle or hibernated Janet agent, then press `U`. Check the room, handle, session ID and warnings. Press `y` to switch workspaces or `Esc` to cancel. If the whole preview doesn’t fit, enlarge the terminal first.

Cant needs a clean saved workspace with no pending work, open PTYs or live `workspace/pin` data. Save any pins elsewhere before unpinning them. The first **Upgrade** parks the original workspace and starts fresh with the current tools. Press `U` again to review **Restore**. It reopens the original and parks any saved state from the newer workspace. Upgrading again reopens that saved state, or starts fresh if the agent never used the newer workspace.

Definitions stay on their own side. REPL history, result IDs and output handles don’t transfer. Neither switch replays code, resets the conversation or changes the room. Both workspaces need compatible runners and saved state. **Reset or close discards both REPL images**, not separately saved module drafts. If the connection drops, open a new preview to check which workspace is active. Kea never retries the switch.

**Remove a peer:** Press `a`, select an idle or resumable peer’s card, then press `D`. Check the handle, room and session ID. Press `y` to permanently delete that session, its history and all bindings the peer owns outside `room/`, or `Esc` to cancel. Room chat, Notes, `room/*` bindings and other agents stay. Kea rechecks the peer before sending and never retries. If the outcome is unknown, check the room before trying again.

**Press `Enter` on a card for full-screen Activity.** Calls run oldest to newest, with the latest open. `k` goes to an older call, `j` to a newer one. Use `PgUp`/`PgDn` to read the selected call’s wrapped code and output, and `Enter` to fold or reopen it. These keys pause following. `G` jumps to the latest call and follows again. `Esc` returns to the cards, then to chat.

Activity shows recent calls retained by Cant, including any truncation in the source. Timestamps and short excerpts of that agent’s room messages appear where history provides timing. Janet code is highlighted locally, never executed by the reader.

## Approvals

A waiting agent gets an amber card without interrupting your typing. Press `a`, select that agent and press `p` to see what it’s asking. Use `[` / `]` for other requests from that agent and `PgUp` / `PgDn` for details. The folder shown belongs to the session, not necessarily the command.

Use `j` / `k` or the arrows to choose a response, `Enter` to review it, then `y` to send. `Esc` backs out without answering. **Kea only offers “Trust” or “Always” when the harness does.** For example, Codex’s *Allow for session* is not permanent. Kea shows the supplied choices, checks the request again before sending, and never stores a blanket approval or retries a response.

## Reset context

- **One agent:** Press `a`, select the agent, then press `R`. Check the name and press `y`. Cant clears that agent’s local turn history, context and watches, then puts it to sleep. Room chat, Board and other agents stay intact.
- **Whole room:** Press `,` → Room → `R`. **Keep Notes** starts checked. `Space` toggles it. Type `reset` and press `Enter` to confirm, or `Esc` to cancel. This erases chat, agent contexts and shared room data, including decisions, frictions and receipts. Only the saved Notes cards survive if checked. Room settings, attached folders and your local chat draft stay. In a room with a steward, Cant removes peers and keeps the steward. Otherwise it removes only stopped agents.

Neither reset can be undone. Wait for affected agents to finish first. Kea never retries a reset or falls back to deleting Notes if Cant can’t keep them. If the connection drops before confirmation, check the room before trying again.

## Board

Press `b` while reading a room. Switch with `Tab` / `Shift+Tab` or jump by number. `Esc` returns to chat with your draft and reading position intact.

- **1 Overview** shows the room’s direction, active work, decisions, questions, open frictions and three newest receipts. `Space` expands or collapses the overview. `Enter` opens Ledger.
- **2 Notes** is the same editable card view as `n`. Switch tabs from Cards, not while editing or reviewing a queue.
- **3 Ledger** lists receipts newest first. `j`/`k` selects a receipt. Wide terminals preview it beside the list. `Enter` opens the full summary, verdict and checks. `Esc` returns to the list.

Use the wheel, arrows, `j`/`k`, `PgUp`/`PgDn` or `g`/`G` to move through Overview and receipt details. `r` refreshes. Overview and Ledger read live sessions and existing Cant bindings (`room/digest`, peer status and progress, `room/frictions`, `room/receipts`). Reading a receipt never reruns its checks.

**From an agent:** With the [Kea adapter](PROJECTS.md#ownership-and-lifetime) connected, search live help for `board.receipt`, `board.friction` or `board.digest`. These write shared room data immediately, as the calling agent, even without an attached folder. For example, after verifying a change in PsychoScript:

```js
cant().board.receipt({id: "cli-check", summary: "CLI check passed", checks: ["blood check"]})
```

Use a distinct ID per receipt or friction. Each list keeps the newest 64 items, with updates moved to the front. Reusing a receipt ID replaces its author and evidence. Include all current checks, verdict, commit and context; old evidence and metrics are cleared.

For a digest replacement, read `room/digest` with metadata first and pass its **binding** revision as `expected_rev` (0 only if absent). Each successful write returns `{key, rev}`. On conflict or missing confirmation, reread the binding and review before writing again.

## Notes

`n` opens the current room’s shared `room/notes` cards with completed notes hidden. Press `D` to show or hide them locally. Lowercase `d` marks the selected note done or reopens it. Use `hjkl` or the arrows to move and `HJKL` to reorder. `a` adds a note, `e` edits and `c` cycles colour. Assigned notes stay under steward control. In the editor, `Tab` changes colour, `Alt+Enter` adds a line and **Enter saves to the room**. `Esc` cancels the edit. The chat draft is separate.

In Cards, `t` generates or replaces the selected note’s title and tags. `T` fills only missing titles or tags on unfinished notes. Both send note text to Cant’s configured small model via Janet, one note at a time. Saving a note never calls the model. You can move around while labeling; `Esc` discards the batch before saving (an in-flight request may still finish). All labels save together against the original revision, without replacing note text.

`N` opens the queued and pending notes. `Space` marks cards. `Enter` drafts the marked notes (or the highlighted one) in room order. Review and edit before **Ctrl+S posts to the room, addressed to the steward**. Enter only adds a line in this draft. Other `@` mentions are neutralized. Sending does not mark notes done.

Writes require the exact binding revision, never an unconditional overwrite. If someone changes the notes while you're editing, `Ctrl+R` reloads the room and keeps your text as an **unsaved new note**, or `Esc` discards the edit and `r` reloads. Check the room before retrying an unconfirmed save or post.

## Compaction

In a room, run `:checkpoint`. Use `j`/`k` to inspect an agent’s context, active checkpoint and last checkpoint statistics. `~` means estimated. Percentages use the smaller of the model window and the harness compaction ceiling. An estimate can warn but **never triggers a rotation**. `Esc` returns to your draft. Opening the inspector does not checkpoint anyone.

**Earlier rotation is opt-in per public room.** In the window that owns the Cant policy connection, `-`/`+` stages a room cap in five-point steps (50–95%). Check the proposed value and press `Enter` to apply it. `r` then `Enter` restores Cant’s defaults. `Esc` discards unapplied edits. For example, a 75% cap brings an 80% driver forward to 75%, leaves a 70% driver at 70%, and never enables an Off driver. The cap covers all eligible agents in the room, including while you view another room. It lasts until you clear it, disable or reload Compaction, disconnect, or quit this window. It does not edit Cant settings.

Kea’s Wasm extension decides whether an exact reading warrants an earlier checkpoint at a clean turn boundary. Cant alone creates the checkpoint and rotates the session. Native rotation continues without Kea or if the extension fails or times out. Older daemons, other windows, and private rooms get a read-only inspector. Toggle Compaction under `,` → `5`; turning it off leaves Usage and Voice alone.

## Usage and extensions

In a room press `u`, then `1` Overview, `2` Models or `3` Sessions. `t` cycles 14 days / 12 weeks / 24 hours (UTC); `m` cycles tokens, turns and reported cost. `g` groups Overview by harness or model. `r` refreshes, `PgUp`/`PgDn` or the wheel scroll, and `Esc` returns. In Sessions, `j`/`k` selects an agent and `Enter` opens its room.

**Remaining** shows the percentage left in each provider window and the time to reset. Opening Usage or pressing `r` runs two independent, time-limited checks on background workers. These can contact the providers through the installed CLIs on `PATH`; Kea does not send a model prompt or read credential files. Resizing or changing tabs does not probe again.

- **Codex:** `codex app-server` → `account/rateLimits/read`. If unavailable, a **cached** reading can come from recent local rollouts (at most 24 hours old, unexpired windows only).
- **Antigravity:** `agy usage --json` reports remaining quota by model group and window.
- **Claude Code:** [status line data](https://code.claude.com/docs/en/statusline) is opt-in. To try it for one Claude session without editing settings, start it with:

  ```sh
  claude --settings '{"statusLine":{"type":"command","command":"bkea claude-statusline"}}'
  ```

  After a normal reply on a supported plan, press `r` in Usage. The command prints a status line and saves only remaining percentages and timestamps in `~/.cache/blood-kea/claude-quota.json` (0600). These readings are **cached**, not live queries. With an existing status line, pass the same JSON to `bkea claude-statusline >/dev/null` from your script instead of replacing it.

History is a **partial local sample**, not a billing report. Kea reads bounded tails of recent JSONL logs for Pi, Cant Pi, Antigravity, Claude Code (`~/.claude/projects`) and Codex (`~/.codex/sessions`). Missing prices stay unknown. Cant's live context gauges show current occupancy, not historical spend. Quota replies, logs and session data stay outside Wasm.

Press `,` then `5` to inspect the bundled [Wasm extensions](extensions/README.md). `j`/`k` selects an extension, `Space` toggles it for all rooms and `r` reloads preferences and the embedded modules. The setting lives in `$XDG_CONFIG_HOME/blood-kea/extensions.json` (default `~/.config/blood-kea/extensions.json`), not Cant's config. Disabled Usage doesn't register `u` or start history reads or quota probes.

## Voice

Press `,` → `5` → `v` to select Voice. The first check looks for `pw-record`, tries a WebSocket handshake with the local speech server and checks for a managed install. `t` repeats it. None of this opens the mic. **Space enables dictation; it does not install anything.**

- **Existing setup:** if `pw-record` and a compatible Sherpa-ONNX server at `ws://127.0.0.1:6006` are available, Kea prefers them. Use only a service you trust: the connection is local but unauthenticated. Kea does not read Rust Kea’s command configuration or modify its service.
- **Fresh install (Linux x86-64):** `i` reviews the managed setup. Read to the bottom (`PgDn` if needed), then `y` confirms. Requires `/usr/bin/curl`, `/usr/bin/bzip2`, ALSA (`libasound.so.2`) and about 1.3 GB free. The two pinned GitHub releases download ~867 MiB; only the microphone executable and [Nemotron 3.5 streaming model](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b) files are kept (~690 MiB). Review the model license before installation. The recognizer runs on demand without a server. `Esc` cancels an in-progress download; retry with `i`.
- **Removal:** `d` reviews removal, `y` deletes the owned files under `$XDG_DATA_HOME/blood-kea/voice` (default `~/.local/share/blood-kea/voice`). Files that no longer match the install receipt require manual attention. Removal and enablement are separate.

Back in a room, press `v` in Read mode. The composer shows the transcript as you speak. **Space or Enter stops and sends** the final words; `Tab` stops for review instead. If you already have a draft, all three keys append the words as one undoable edit for review without sending. For the on-demand recognizer, pause until your last words appear: it uses the last displayed text. `Esc` or `Ctrl+C` while recording cancels and keeps the draft. Recording is limited to five minutes and 16 KiB of transcript. Audio is captured on the machine running Kea, not your SSH client.
