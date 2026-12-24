# Programmable projects in Kea

**Implemented:** automatic discovery and Blood Check, Test and Build, from the TUI or a managed Pi agent. See [README.md](README.md) for keys. Custom providers and remote workers are proposals.

Kea owns detection, execution, parsing and display. Cant exposes five capabilities over a live adapter. No project-specific Cant code, installed prelude, new daemon, room prompt edits or changes to Cant's `workspaces/*` leases.

## What works now

Start `bkea` or `bkea attach <room>`. In a room agent's Janet REPL, external bindings live under `tools/` and use JSON string keys. Other guests or drivers aren't assumed to support this route. Use the binding returned by live help, not a cached function from a previous connection.

```janet
(capabilities/search "project.actions")
(def info (tools/project/actions "blood-kea"))
(info "actions")   # blood.check, blood.test, blood.build
(def req (tools/project/test "blood-kea"))   # or project/check, project/build
(def run-id (req "run_id"))

# Later in the same agent session:
(def r (tools/project/result run-id))
(r "status")
# On a failed test, or on compiler errors:
((r "report") "failures")
(->> ((r "report") "diagnostics") (group-by |($ "file")) keys)
```

- **Actions** resolves a unique attached basename to `{project, cwd, evidence, actions}`. Kea checks the root path and marker metadata, not repository contents. `package.blood` and `workspace.blood` together still mean one set of recipes. No evidence means `actions: []`. Nothing runs. No caller-supplied path, flags or shell text.
- **Check, Test and Build** start the named action immediately, without a confirmation prompt. The immediate reply has `run_id`, `action` (e.g. `blood.test`) and `status: "running"`. Run one command per call and poll the receipt for completion. Busy, unavailable or ambiguous targets fail instead of queuing work. Don't automatically retry an unconfirmed request.
- **Result** reads a receipt, never starts a process. States are `running`, `stale`, `passed`, `failed` and `error`. A completed report contains `status`, optional `exit_code`, `diagnostics` and `message`. Test adds `passed`, `failed` and `failures` (bounded descriptions); a successful Build includes `artifact`. Optional fields can be null. Diagnostics carry `text` and optional `file`, `line`, `column`. Keep errors without locations. No automatic file opens, edits or chat posts.

## Ownership and lifetime

```text
TUI: f → Enter → choose → r ───────────────────────────┐
Pi → Cant → project_adapter.blood → run / result ─────┴→ Desk (project_state.blood)
    actions → project.blood                                │ dispatch once
                                                          ↓
                          worker → validate_project → ProjectRunner → parse by action
```

**Connection.** `main.blood` forks the adapter alongside the interactive workers. The dedicated socket uses `AttachAdapter` with global scope and a unique ID. One Kea owns a nonblocking lock next to the resolved Cant socket. Others wait in Standby and retry. The empty lock file can remain after exit; ownership is the open descriptor, not the file's presence. Shutdown closes the answer channel and joins the task. Reconnect registers fresh capabilities, never replays a request. Takeover doesn't migrate runs. The old `bkea projects <room>` prototype is retired: stop any old instance to release its lock.

**Routing.** Names are visible daemon-wide. Kea resolves `InvokeCapability.caller_session_id` against fresh live Pi sessions, direct `channelId` and current membership in an accessible, open, non-ephemeral room. No guest-provided session/room ID or fallback to `Desk.project_dir()`. Each agent sees its own attachments even when the human changes rooms. Managed dispatch in this Cant version uses `with_pi`; `SessionStart.system_prompt` carries a short conditional hint only for Pi starts in regular rooms with folders. Existing sessions can discover the binding without it.

**Dispatch.** `Desk` owns a single running slot and the previous receipt in memory. A managed agent’s request returns a running receipt and dispatches one typed command; polling never dispatches work. Agent requests do not depend on the visible room, selection or any keystroke. The UI shows who started the run. Only the requesting session in the original room can poll it. Local runs use `r` on the displayed plan and aren’t shared with agents. A stale keypress can’t rerun a result that arrived after the last paint.

**Execution.** The worker revalidates the caller, attachment revision (`workspacesRev`), path, markers and selected action immediately before spawn. Detach/reattach invalidates a run, even at the same path. The checkout is mutable, not a sandbox or snapshot. Commands run in the displayed directory with null stdin, bounded stdout/stderr (1 MiB each) and a time limit. Quit joins running work. The UI and REPL get summaries and up to eight findings, not a raw log.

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

## Verification

- [x] **Discovery:** scripted room and filesystem tests cover both markers, duplicate names, symlinks, attachment revisions and wrong callers.
- [x] **Lifecycle:** isolated Cant 0.1.0 daemon with two private rooms, same-name folders, real managed Janet sessions and scripted Pi drivers. Verify room-specific discovery while switching rooms, existing tools, second-window standby and takeover, restart and clean unmount.
- [x] **Check:** disposable Blood package, no source edits in the real checkout. Check the local run key in a narrow PTY. Verify that an agent can start a run without any terminal input, inspect a failure, fix it, and recheck. Scope receipts to the requester.
- [x] **State and I/O:** exercise stale rendering, late replies, busy rejection, expired calls, polling without replay, attachment changes and lost adapter. Exercise timeout, simultaneous stdout/stderr, oversized output and parser drift. Run `blood check`, `blood test`, `blood lint *.blood`.

## Design beyond Blood (proposed)

The useful pipe is **result → ordinary data → next decision**. Filter errors, compare failed tests, render a private preview or hand a specific build artifact to a terminal tester. The customization examples below are sketches, not installed bindings.

A **checkout** is one concrete attached folder on one host. Don't infer equivalence from a basename or Git remote. A **provider** offers actions from bounded root facts, produces plans and optionally parses captured output. Only the host executor runs processes. Keep this a small set of Blood functions until a second provider proves a shared interface worthwhile.

### Automatic discovery, deliberate execution

On attach, open or refresh, inspect the attached root off the UI thread. Start with filenames and bounded, regular-file reads via `std.sys.Fs`. Don't follow links outside the root, load code from the repo, run tool probes or scan the whole tree. Coalesce refreshes; discard replies for an old room, root or generation. An unrecognized folder is still a useful project.

| Evidence at the selected root | Offers | Parsing strategy |
| --- | --- | --- |
| `package.blood` and/or `workspace.blood` | One Blood provider: check, test, build | Verify `--json` output against real success and failure fixtures; preserve raw output on drift. |
| `Cargo.toml` | Cargo check, test, build | Cargo JSON diagnostics where available. Don't claim compiler messages are test results. |
| `justfile`, `Justfile`, `.justfile` | Just provider; discover named recipes and required inputs | Prefer an explicit, reviewed `just --dump --dump-format json` import over inventing a Just parser. Detection alone runs nothing. Don't guess arguments or execute recipes to discover them. |

**Compose providers, don't classify a repo as one language.** This repo's root is Blood, `extensions/` is another Blood workspace and `extensions/runtime/` is Rust. Keep them separate unless the user selects a subproject. A root build is not a promise to bootstrap `extensions/build.sh`.

Keep `cargo.test` and `just.test` independently addressable. For unqualified `test`: explicit local choice → sole matching offer → ask. No silent tie-breaker. Cant's own `Justfile` clears inherited `CANT_*` variables before running tests; a bare `cargo test` isn't equivalent. Show the evidence and let the user remember a default per checkout. If it disappears, ask again.

**Customization ladder:** use the defaults → remember an alias or hide an offer → define a local named action with literal argv and an existing parser → add a provider. Store choices in Kea's user config, not Cant. A checked-in recommendation is a proposal, not permission. Start with built-in Blood functions behind one contract. Prove a second parser can plug in without changing the UI or adapter before designing a package ABI.

## What customization should cost

For this checkout I should be able to teach Kea a new action and make it the default without writing a plugin. Illustrative local preference, not a committed file format:

```json
{
  "actions": {
    "local.release": { "argv": ["blood", "build", "--release", "-o", "bkea"] }
  },
  "defaults": { "build": "local.release" }
}
```

Now `(project/build "blood-kea")` and **Build** both propose the release command. `blood.build` still means the built-in action. Use a provider only when a new detector or parser is needed.

## Later cuts

| Cut | Smallest demo and decision | Likely Blood Kea footprint |
| --- | --- | --- |
| **2 · Prove extensibility** | Add Cargo and Just. Exercise a real Cargo + Just collision, a remembered choice disappearing and an explicitly selected nested root. Add a custom action without touching Cant or REPL signatures. | New `project_cargo.blood`, `project_just.blood`, `project_prefs.blood`; extend provider, UI and fixture tests. ~300–550 lines. |
| **3 · Make results travel** | Pipe failed tests into a private view. Run a built binary through a PTY worker. Change the binary underneath it and prove we don't test the wrong artifact. | Kea result, artifact and view modules; no new language-specific Cant calls. |
| **4 · Automate and distribute** | A local opt-in hook checks on save, coalescing changes and ignoring its own outputs. Then run the same plan on a second host with an explicitly matched checkout. | Separate design review for event sources, worker transport, permissions, snapshot transfer and recovery. |

## Longer term: packages, not prompt collections

A Kea package can supply **functions** for mechanics, **skills** for judgment, **views** for people and **hooks** for reviewed event → action rules. A useful REPL experiment can graduate into a versioned Kea function with a schema and tests. Don't depend on one agent's live REPL state. Reuse cross-harness skill delivery for instructions; an enabled skill doesn't install an executable or grant access. Reuse the bounded guest/host pattern in `extensions/README.md` if third-party parsers become worthwhile; today's Wasm ABI isn't a project plugin API.

A worker can be a plain process or an agent. A host advertises available tools and named checkouts. Kea matches the plan to those facts. A dirty local tree and a clean remote checkout are different inputs: offer **run here**, **review a snapshot**, or **cancel**. Never silently sync, push or land. Existing Cant slots can provide local isolated checkouts; they aren't host discovery or a sandbox.
