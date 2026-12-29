# Programmable projects in Kea

**Implemented:** automatic discovery of Check, Test, Build and Format across Blood, Cargo, JS/TS, Bazel and Just, from the TUI or a managed room agent, plus [local Janet hooks](#local-janet-hooks). See [README.md](README.md) for keys. Custom providers and remote workers are proposals.

Kea owns detection, execution, parsing and display. Cant exposes six Project tools and three [Board writes](README.md#board-and-notes) over one global adapter. No project-specific Cant code, installed prelude, new daemon, room prompt edits or changes to Cant's `workspaces/*` leases.

## What works now

Start `kea` or `kea attach <room>`. Search live help for `project.actions` in the agent's REPL. A managed PsychoScript launch supports Pi, Agy and Codex; Janet and Monty support Pi and Agy. Use the current binding, not a saved tool handle. A standalone JS REPL or a room route is not a managed launch.

| Guest | Inspect only | Start one check | Poll with its ID |
| --- | --- | --- | --- |
| PsychoScript | `cant().project.actions("kea")` | `const run = cant().project.check("kea")` | `cant().project.result(run.run_id)` |
| Monty | `project.actions("kea")` | `run = project.check("kea")` | `project.result(run["run_id"])` |

In Janet, external tools live under `tools/` and results use JSON string keys. Run the start form only once:

```janet
(capabilities/search "project.actions")
(def info (tools/project/actions "kea"))
(info "actions")   # blood.check, blood.test, blood.build
(def req (tools/project/test "kea"))   # or project/check, project/build
(def run-id (req "run_id"))

# Later in the same agent session:
(def r (tools/project/result run-id))
(r "status")
# Only after completion, if a report is present:
(r "report")
```

- **Actions** resolves a unique attached basename to `{project, cwd, evidence, actions}`. Kea checks markers and reads bounded manifests, without executing code. `package.blood` and `workspace.blood` together still mean one set of recipes. No evidence means `actions: []`. Nothing runs. No caller-supplied path, flags or shell text.
- **Check, Test, Build and Format** start the named action immediately, without a confirmation prompt. A bare folder name picks the first provider offering that kind. To choose another, pass `"demo:just.test"` to `project.test` or `"demo:cargo.format"` to `project.format`. A missing or wrong-kind ID fails without falling back. A colon selector that also names a literal attached folder is rejected as ambiguous. **Use trusted projects only:** all actions can run checkout code; Format can rewrite the entire project. The immediate reply has `run_id`, `action` (e.g. `blood.test`) and `status: "running"`. Run one command per call and poll the receipt for completion. Busy, unavailable or ambiguous targets fail instead of queuing work. Don't automatically retry an unconfirmed request.
- **Result** reads a receipt, never starts a process. States are `running`, `stale`, `passed`, `failed` and `error`. A completed report contains `status`, optional `exit_code`, `diagnostics` and `message`. Blood and Cargo tests can add `passed`, `failed` and `failures` (bounded descriptions); only a successful Blood Build includes `artifact`. Optional fields can be null. Diagnostics carry `text` and optional `file`, `line`, `column`. Keep errors without locations. No automatic file opens, edits or chat posts.

## Choosing an action

Press `f` then `Enter` on a folder. Choose from **Actions** with `↑`/`↓`, `j`/`k` or `←`/`→`. Review the selected command and its effects together. Press `Enter` or `r` to run once. Page through long results with `PgUp`/`PgDn`. When the run finishes, run it again or choose another action directly. `h` opens Hooks for the same folder. Providers compose in this order; `Cargo.toml` and `Justfile` can offer different tests in one checkout.

| Root evidence | Actions, in order when available |
| --- | --- |
| `package.blood`, `workspace.blood` | Blood Check, Test, Build. No Blood formatter. |
| `Cargo.toml` | `cargo check --message-format=json`, `cargo test`, `cargo build --release --message-format=json`, `cargo fmt --all` |
| `package.json` | Package manager scripts or tools for Check, Test, Build and Format (below). |
| `MODULE.bazel`, `WORKSPACE.bazel`, `WORKSPACE` | `bazel build --nobuild //...`, `bazel test //...`, `bazel build //...`, `buildifier -r .` |
| `justfile`, `Justfile`, `.justfile` | `just` plus the first recognized public, top-level, argument-free recipe in each group: `check/ci/lint/typecheck/clippy/vet`, `test/tests`, `build/release`, `fmt/format`. No imports or aliases resolved. |

Discovery rejects linked markers and reads only a regular `package.json` and Justfile (64 KiB each at most). JS uses `bun.lock`/`bun.lockb`, then `pnpm-lock.yaml`, then `yarn.lock`, otherwise npm. If there is no local lock (including `package-lock.json`), the nearest lock up to eight parents away selects the manager. Scripts still come from the attached package. The manager prefixes the action ID, e.g. `pnpm.check`. The first matching script wins: `check/typecheck/type-check/lint`, `test/test:unit`, `build`, `format/fmt/format:write`. Without one, Kea offers declared TypeScript (`tsc --noEmit`), Bun's `bun test`, Vite (`vite build` for a dependency or root config), and declared Biome or Prettier (write mode, whole project), as applicable. Fallback tools use `npm exec --no --`, `pnpm exec`, `yarn exec` or `bun run` rather than asking to install a missing tool. Install dependencies yourself. Scripts can still run arbitrary code.

**Bazel packages.** Attach a directory containing `BUILD.bazel` or `BUILD` to focus on one subtree. Without a local workspace marker, Kea checks up to twelve non-linked parent directories for the nearest Bazel root. For a package at `services/billing`, Check targets `//services/billing/...`, as do Test and Build. Kea accepts letters and digits (ASCII), `_`, `.`, `+` and non-leading `-` in package segments, excluding `.`, `..` and `...`. The working directory never moves up: `buildifier -r .` and the hook scanner stay inside the attached folder. Attach the root for `//...`.

**Bazel CLI.** Kea looks only for `bazel` and `bzl` in absolute `PATH` entries, checking executable files and installed symlinks outside the checkout without running them. A regular `.bzlversion` or `.aspect` file or `.aspect` directory at the workspace root prefers `bzl`; otherwise `bazel` wins. A single installed CLI wins either way. With neither installed, the preferred name appears in the command and launch error. No marker contents become commands. Action IDs stay `bazel.*`.

Non-Blood commands have a 120 s limit (Build: 180 s). Kea uses their exit status, Cargo compiler JSON and test output, or bounded text with recognized file coordinates. A Build can update the project's normal output directory.

## Ownership and lifetime

```text
TUI: f → Enter → choose → Enter/r ────────────────────────┐
Agent → Cant → src/project/adapter.blood → run / result ──┴→ Desk (src/project/state.blood)
    actions → src/project/project.blood                       │ dispatch once
                                                              ↓
                              worker → validate_project → ProjectRunner → parse by action
```

**Connection.** `ProjectAdapter` in `src/project/adapter.blood` runs only over a Unix socket. With `--url` or `CANT_URL` over TCP, Kea skips the local adapter. You can still run actions from the Projects panel.

The dedicated socket uses `AttachAdapter` with global scope and a unique ID. One Kea owns a nonblocking lock next to the resolved Cant socket. Others wait in Standby and retry. The empty lock file can remain after exit; ownership is the open descriptor, not the file's presence. Shutdown closes the answer channel and joins the task. Reconnect registers fresh capabilities, never replays a request. Takeover doesn't migrate runs.

**Routing.** Global registration doesn't grant access. Use a launch-bound Cant host. It checks the managed launch, guest and driver at dispatch; a stopped session can't recall work already sent. Kea resolves `InvokeCapability.caller_session_id` against fresh active sessions and requires a direct `channelId`, current membership by ID and an open, non-ephemeral room visible to the Kea user. There’s no guest-supplied room or session, parent lookup or fallback to the foreground folder. In regular rooms, new supported agents get a Board discovery hint and, if folders are attached, a Project hint. Existing sessions can search without hints.

**Pooled slots.** Keep using the attached name, e.g. `"kea"`. If the session's cwd is a slot leased to that session in this room for that folder, discovery and all four actions use the slot. A successful lookup with no matching lease uses the mounted checkout. If a required pool lookup fails or reports that folder unavailable, Kea stops discovery or launch rather than guessing which checkout to use. Check `cwd` in `project.actions`, especially before Format. Local runs and hooks stay on the mounted folder.

**Board.** These are separate permissions: disabling `room.set` does not disable `board`. Disable `board` or individual paths such as `board.receipt` to restrict them. The adapter reads and writes as the caller in that same room, with no project required. To record a receipt, Janet takes one JSON map, e.g. `(tools/board/receipt {"id" "cli-check" "summary" "CLI check passed"})`; Monty takes keyword arguments, e.g. `board.receipt(id="cli-check", summary="CLI check passed")`. These are alternative writes, not inspection calls.

**Dispatch.** `Desk` owns a single running slot and the previous receipt in memory. A managed agent’s request returns a running receipt and dispatches one typed command; polling never dispatches work. Agent requests do not depend on the visible room, selection or any keystroke. The UI shows who started the run. Only the requesting session in the original room can poll it. Local runs use `Enter` or `r` on the displayed plan and aren’t shared with agents. A stale keypress can’t rerun a result that arrived after the last paint.

**Execution.** The worker revalidates the caller (including driver and cwd), attachment revision (`workspacesRev`), resolved path and lease, markers, action ID and argv immediately before spawn. Detach/reattach invalidates a run, even at the same path. The checkout is mutable, not a sandbox or snapshot. Commands run in the displayed directory with null stdin, bounded stdout/stderr (1 MiB each) and a time limit. Quit joins running work. The UI and REPL get summaries and up to eight findings, not a raw log.

- `blood check --json` (4 s): compiler diagnostics.
- `blood test --json` (120 s): runs project code. Blood 0.0.19 counts cached passes in `passed`, not `executed`. Failed assertions include test names and details; refusals (including no matching tests) aren't passes.
- `blood build --release --json -o <new-directory>/app` (180 s): Blood can return the same `stage: "check"` JSON as Check. Require both compiler success and a nonempty regular output. Discovery suggests a name. Each agent request or fresh local inspection chooses its own output path. At launch the runner exclusively creates the directory under `/tmp` (mode `0700`). No automatic launch, install, extension bootstrap, or reuse of existing output. Keep the artifact only as long as needed; a path isn't proof of later identity.

**What Blood actually emits.** In a disposable package, Blood 0.0.19 (`5e13f0cd`) emitted one stdout JSON object per `blood check --json`, empty stderr on both runs. Exit 1 had `ok: false` and `diagnostics: string[]`, **not span objects**. Exit 0 after the fix had `ok: true`, `diagnostics: []`. Example string:

```text
[check] rejected type_mismatch: expected `str`, found `bool` (probe.greet) at lib.blood:4:5 (expr 0)
 --> lib.blood:4:5
  |
4 |     true
```

Preserve the text. Extract optional file and 1-based line/column from a recognized `-->` line, working from the right. An unfamiliar diagnostic still counts. Only report Passed for a successful exit with a valid affirmative check response. Distinguish compiler rejection from missing tool, timeout, truncated or unreadable output. No automatic file access based on a diagnostic.

## Local Janet hooks

**Try it without a config file.** In a normal room press `f`, pick a trusted Blood folder, `h` → `Space`. Wait for **Watching (built-in)**. The first scan is a baseline, not a run. Save a `.blood` file; a burst of edits should give you one Check. Try a type error, then fix it. `f` → `Enter` on that folder shows diagnostics. `f` → `h` shows the loaded rules and recent activity, newest first. No chat posts.

- `Esc` leaves the panel. `p` opens the project actions. `Space` pauses or resumes from a new baseline; already dispatched commands finish normally. While watching, `r` rereads the rules and resets history and one-shot IDs. Fix a load error and press `Space` to try again.
- The watch belongs to **one exact room, attachment revision and folder per window**, not to a basename or an agent. Watching another folder replaces it. Changing rooms, changing attachments, losing the feed or quitting stops it. A fresh window starts off. Use the Projects **Ready** window to observe agent actions; other windows don't receive its results.
- Kea reads `$XDG_CONFIG_HOME/kea/hooks.janet` (default `~/.config/kea/hooks.janet`) for a read-only preview and again on start, resume and reload. Absent means the first available Check on save and a notice on failure. With built-ins, `f` toggles **Format on save** (off initially) when a formatter exists. Set it before starting or while paused, or toggle during a watch to reload immediately. Format runs first; only a pass starts Check, if offered. A failed Format notifies instead. A file **replaces** the defaults; invalid rules stop the watch. Kea never loads hooks from a repository. Review [examples/hooks.janet](examples/hooks.janet) before copying: custom rules can run **Test** and **Format** as you, independently of the built-in toggle.

A file is a Janet expression returning a tuple of rules. This one checks edits and notifies once on the first successful Check:

```janet
[(hooks/on :project/changed :check-on-save
   (fn [event] [:run :blood.check]))
 (hooks/once :check/finished :green
   (fn [{:status status}]
     (if (= status :passed) [:notify "Back to green!"])))]
```

The second argument is a unique keyword ID (1–48 ASCII letters, digits, `-` or `_`). `hooks/once` is consumed when its effect fires, not when an event arrives. Pause/resume preserves fired IDs. Use `def`, `fn` and `if` rather than REPL macros like `defn` or `when`. Helpers can return closures; see the named-test example in the sample file. Return `nil` for no action. Any event can return `[:notify "text"]` (one nonblank line, ≤512 UTF-8 bytes). Notices stay local. Use exact discovered IDs in `[:run :action-id]`. Only these transitions are allowed; Build can never be triggered by a hook:

| Event | Data in addition to `:event` and `:project` (folder name) | Permitted run |
| --- | --- | --- |
| `:project/changed` | `:paths`, relative to the folder, including creates and deletes | Format or Check, e.g. `[:run :cargo.format]` |
| `:format/finished` | `:status` and `:message` | Check only after a pass, e.g. `[:run :cargo.check]` |
| `:check/finished` | `:status` — `:passed`, `:failed` or `:error`; `:message` | Test only after a pass, e.g. `[:run :blood.test]` |
| `:test/finished` | Same, plus `:tests` (exact name → `:passed` or `:failed`) and `:failures` (display summaries) | None |
| `:build/finished` | `:status`, `:message` | None |
| `:usage/changed` | `:provider` (`"codex"` or `"agy"`), `:remaining` (minimum % across live windows) | None |

`blood test --list` shows qualified test names. The test map contains fresh, unambiguous observations only, bounded to 32 KiB. Cached passes count in totals but **not** in this map. Missing, skipped or truncated results aren't passes. Usage reports the first live minimum and changes to it, per provider. Only the latest pending reading matters. Open Usage or refresh it as usual; hooks don't poll providers, count expired windows or use cached readings.

### Execution and limits

- `src/hooks/files.blood` polls metadata about every 400 ms on a worker. Watches source and config files through four directory levels (4,096 entries total). Skips symlinks, hidden directories, `node_modules`, `vendor`, `target`, `build`, `dist`, `out` and `bazel-*`. `src/hooks/state.blood` waits 500 ms after the last observed change, coalesces saves during a run and rescans before dispatch. A newer observed save cancels queued follow-ups. During Format, polling pauses. Kea takes a new baseline before delivering `:format/finished`, so formatter writes do not trigger another Format. Edits made during that interval also become part of the baseline. Check and Test allow a follow-up save during a run or on the first poll afterward. If the same paths change again during the next automated cycle, Kea pauses the watch to break a possible feedback loop. Check for generated reports in watched paths before resuming with `Space`. This is a mutable checkout, not a file snapshot.
- One matching run per event, in rule order. Local, agent and hook completions for this folder can produce events. The scheduler uses the same single slot and fresh pre-spawn validation as Projects. Consecutive hook runs reuse one receipt slot so they don't immediately evict an agent's result. History (12 entries) and pending completions (8) are in memory only.
- `src/hooks/janet.blood` runs the user file (≤16 KiB, ≤16 rules) in a fresh Pure VM via `cant-janet-runner --room-compute`. No live REPL bindings, filesystem tools, shells, agent calls or daemon writes. State is JSON data, never evaluated as code. The runner limits state to 64 KiB; Kea bounds execution to one second and output to 512 KiB. Kea validates effects and owns command arguments. A bad reply or timeout stops the watch; inspect the panel, fix the file and resume.

## Verification

- [x] **Discovery:** scripted room and filesystem tests cover both markers, duplicate names, symlinks, attachment revisions and wrong callers.
- [x] **Lifecycle:** isolated Cant 0.1.0 daemon with two private rooms, same-name folders, real managed Janet sessions and scripted Pi drivers. Verify room-specific discovery while switching rooms, existing tools, second-window standby and takeover, restart and clean unmount.
- [x] **Check:** disposable Blood package, no source edits in the real checkout. Check the local run key in a narrow PTY. Verify that an agent can start a run without any terminal input, inspect a failure, fix it, and recheck. Scope receipts to the requester.
- [x] **Hooks:** isolated two-room terminal with real Blood and Janet. Five quick saves → one failing Check, then repair. Pause/resume without replay, reload Check → Test rules, one notification across two named passes, no further starts after a room switch. Simulated quota results exercise the Usage hook without probing accounts.
- [x] **State and I/O:** exercise stale rendering, late replies, busy rejection, expired calls, polling without replay, attachment changes and lost adapter. Exercise timeout, simultaneous stdout/stderr, oversized output and parser drift. Run `blood check`, `blood test`, `blood lint *.blood`.

## Future customization (proposed)

A checkout is one concrete folder on one host. Keep nested projects separate unless the user attaches them. A provider offers actions from bounded root facts and optionally parses captured output. Only the host executor runs processes. User preferences could remember a default per checkout or hide offers; checked-in suggestions would not constitute permission.

## What customization should cost

For this checkout I should be able to teach Kea a new action and make it the default without writing a plugin. Illustrative local preference, not a committed file format:

```json
{
  "actions": {
    "local.release": { "argv": ["blood", "build", "--release", "-o", "kea"] }
  },
  "defaults": { "build": "local.release" }
}
```

Under this proposal, `(project/build "kea")` and **Build** would both propose the release command. `blood.build` still means the built-in action. Use a provider only when a new detector or parser is needed.

## Later cuts

| Cut | Smallest demo and decision | Likely Kea footprint |
| --- | --- | --- |
| **3 · Make results travel** | Pipe failed tests into a private view. Run a built binary through a PTY worker. Change the binary underneath it and prove we don't test the wrong artifact. | Kea result, artifact and view modules; no new language-specific Cant calls. |
| **4 · Distribute** | Run the same plan on a second host with an explicitly matched checkout. | Separate design review for worker transport, permissions, snapshot transfer and recovery. |

## Longer term: packages, not prompt collections

A Kea package can supply **functions** for mechanics, **skills** for judgment, **views** for people and **hooks** for reviewed event → action rules. A useful REPL experiment can graduate into a versioned Kea function with a schema and tests. Don't depend on one agent's live REPL state. Reuse cross-harness skill delivery for instructions; an enabled skill doesn't install an executable or grant access. Reuse the bounded guest/host pattern in `extensions/README.md` if third-party parsers become worthwhile; today's Wasm ABI isn't a project plugin API.

A worker can be a plain process or an agent. A host advertises available tools and named checkouts. Kea matches the plan to those facts. A dirty local tree and a clean remote checkout are different inputs: offer **run here**, **review a snapshot**, or **cancel**. Never silently sync, push or land. Existing Cant slots can provide local isolated checkouts; they aren't host discovery or a sandbox.
