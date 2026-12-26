# Projects & Folders

A project in Kea is a folder attached to a room. Press `f` while
reading to see the folders. The first one is the primary folder.
It's where the room REPL and new agents start. Agents already running
stay where they started.

Kea recognizes a Blood project by `package.blood` or `workspace.blood`
at the root. You can run Check from the folder list to see compiler
diagnostics. Test runs project code as you. Build produces a release
binary under `/tmp`. Managed agents can request the same actions with
`project.check`, `project.test` and `project.build`.

A hook is a rule that reacts to an event. Press `f` in a room and `h`
on a folder to see Hooks. The built-in rules run Check after you save
a Blood file and show a notice if Check fails. You can supply your own
rules in `~/.config/blood-kea/hooks.janet`.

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

Pick a trusted Blood folder with `j` or `k` and press `Enter`. Use
`←` and `→` to pick Check. Read the command and press `r` to run it
once. You can leave with `Esc` while it runs. On the result screen
`r` brings the command back for review. A second `r` starts a new run.

Look for **REPL Ready** in Projects. A managed agent in this room can
inspect a folder by its unique name with `project.actions`. The tools
follow the agent's room even when you switch to another one.

The agent's run commands start immediately. Ask for one run and the
final report. The agent can poll `project.result` with the same
`run_id` until the job finishes. If the start reply goes missing,
open the folder with `Enter` to see what ran before requesting another run.

## Watch a save

On the folder press `h`. A custom `hooks.janet` replaces the built-in
rules and can run Test. Review your rules before you press `Space`
to start watching.

With the built-in rules, the first scan records what's there. Save a
`.blood` file at the root of the project. Once edits pause, Kea runs
Check. Reopen `h` to read the history. `Space` pauses the watch.
Changing rooms stops it.

While watching, `r` reloads your hook file. In the next chapter we'll
look at the other features you can reload from inside Kea.
