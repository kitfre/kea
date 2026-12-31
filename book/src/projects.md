# Projects & Folders

A project in Kea is a folder attached to a room. Press `f` while
reading to see the folders. The first one is the primary folder.
It's where the room REPL and new agents start. Agents already running
stay where they started.

Kea looks for Blood, Cargo, JavaScript or TypeScript (including Vite),
Bazel and Just projects at the folder root. One folder can offer all
of them. Kea reads markers without running project code. Use trusted
folders: Check, Test, Build and Format can run code as you. **Format
can rewrite files across the whole project.** Blood has no Format
action. A Blood Build produces a release binary under `/tmp`.

A hook is a rule that reacts to an event. Press `f` in a room and `h`
on a folder to see Hooks. The built-in rules run Check after you save
if a Check is available, and show a notice if it fails. You can supply
your own rules in `~/.config/kea/hooks.janet`.

## Recognize a failed check

When a run finishes, Kea gives the hook an event with a status.
Here's the part of a rule that decides whether to show a notice.
Press `1` then `Enter` to test it on a sample event.

<!-- book-snippet: Match a failed check -->
```janet
(def event {:event :check/finished :status :failed})
(and (= (event :event) :check/finished)
     (= (event :status) :failed))
```

```python
event = {"event": "check/finished", "status": "failed"}
(event["event"] == "check/finished" and
 event["status"] == "failed")
```

```js
const event = {event: "check/finished", status: "failed"};
event.event === "check/finished" &&
  event.status === "failed"
```

```lua
event = {event = "check/finished", status = "failed"}
return event.event == "check/finished" and
  event.status == "failed"
```
<!-- /book-snippet -->

The result is true. The first comparison identifies the job. The
second asks how it went. Both have to match. A test that returns
true or false is called a predicate. Kea's built-in rule also accepts
`error` for trouble with the run itself.

## Give it a try

- Press `Ctrl+P` and change `failed` to `passed` in the event.
  Leave the comparisons alone. The status now rules out a notice.
- Load the original with `Esc` then `1`. Change `check/finished` to
  `test/finished` in the event. Run it again. This time the status
  matches and the job differs.

## Attach a folder

Press `Esc` then `q` to close the book. Press `f` in chat and `+` to
open the path field. Paths can start with `/` or `~/`. Relative paths
start where you launched Kea. Press `Tab` to complete a name. If a
list appears, use the arrows and `Enter` to fill the field. With the
list closed, `Enter` attaches the folder. `d` detaches a folder and
leaves its files on disk.

## Run a check by hand

Pick a trusted folder with `j` or `k` and press `Enter`. Under **Actions**,
use `↑`/`↓`, `j`/`k` or `←`/`→` to pick a Check. Read the command and
warning under **Selected**. Press `Enter` or `r` to run it once. You can
leave with `Esc` while it runs. Use `PgUp`/`PgDn` for long results.
After the run, pick another action or press `Enter` or `r` to run again.

## Focus on one package

In a Bazel workspace, attach a folder with `BUILD.bazel` or `BUILD`.
For example, attaching `services/billing` targets `//services/billing/...`
for Check, Test and Build. Format runs `buildifier -r .` in that folder.
Hooks watch only that subtree. Attach the workspace root for `//...`.

Kea looks up to twelve parents away for the Bazel root. It prefers
`bazel` unless the root has `.bzlversion` or `.aspect`. Then it prefers
`bzl`. If only one is on `PATH`, Kea uses that one. Action IDs still
use the `bazel.` prefix.

For a JavaScript or TypeScript package without its own lockfile, Kea
checks up to eight parents for the nearest lockfile. A package in a
pnpm workspace can run `pnpm run test` without a second lockfile.

## Ask an agent

Look for **REPL Ready** in Projects. A managed agent in this room can
inspect a folder by its unique name with `project.actions`. The tools
follow the agent's room even when you switch to another one.

If the agent is working at the root of its own leased slot for that
folder in this room, the tools inspect and run there. Use the same
folder name and check `cwd` in `project.actions` to see which checkout
Kea found. If Kea can't verify the slot, it stops rather than running
in the wrong folder. Runs you start by hand use the mounted checkout.

`project.check`, `project.test`, `project.build` and `project.format`
start immediately. A folder name selects the first available action of
that kind, in the order above. To choose one explicitly, pass a name
and ID, such as `"demo:just.test"` to `project.test`. JS IDs use the
package manager: Bun, pnpm, Yarn or npm.

Ask for one run and the final report. The agent can poll
`project.result` with the same
`run_id` until the job finishes. If the start reply goes missing,
open the folder with `Enter` to see what ran before requesting another run.

## Watch a save

Press `h` on a folder or in its action list. `p` returns to the actions.
A custom `hooks.janet` replaces the built-in
rules and can run Format or Test. Review your rules before you press `Space`
to start watching.

With the built-in rules, the first scan records what's there. Save a
source file, such as `src/main.rs` in a Cargo project. Once edits pause, Kea runs
Check. Reopen `h` to read the history. `Space` pauses the watch.
Changing rooms stops it.

With built-in rules and a formatter, press `f` to toggle **Format on save**.
It starts off. You can turn it on before `Space` or while paused.
Changing it while watching reloads the rules immediately.
Only a successful Format starts Check. Kea takes a fresh snapshot
after formatting to avoid a loop. An edit you make during Format can
be part of that snapshot too.

While watching, `r` reloads your hook file. In the next chapter we'll
look at the other features you can reload from inside Kea.
