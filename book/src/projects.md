# Projects & Folders

A project is a folder attached to a room. Press `f` while reading to
see the paths. The first folder is primary. New agents start there;
attaching a different folder won't move a running agent.

## Attach a checkout

Press `+` and check the starting value. Use an absolute path, `~/…`
or a path relative to where you launched Kea. `Tab` completes a
directory. If several match, use `↑` or `↓` and `Enter` to fill the
field. With the list closed, `Enter` attaches it.

Cant shows agents the paths, not the contents of every file. Attaching
a folder doesn't restrict file access. `d` detaches the selected folder
without deleting it.

## Check a Blood project

Select a trusted folder with `j` or `k` and press `Enter` to inspect
it. Look for a root `package.blood` or `workspace.blood`. Use `←` and
`→` to choose an action:

- **Check** reports compiler diagnostics.
- **Test** runs checkout code as you. Read the totals and failures.
- **Build** writes a release binary to a new private directory under
  `/tmp`. The report gives its path. Kea doesn't install or run it.

Read the directory and command, paging to the bottom with `PgDn` if
needed. Press `r` to run once. `Esc` leaves without canceling. On a
result, `r` opens a fresh review; it takes another `r` to run again.

A report can count cached passes. Suppose 15 tests passed, including
4 cached results, and 1 failed. How many tests actually ran this time?
Try the numbers below. Expect `12`, not `16`.

<!-- book-snippet: Count fresh test results -->
```janet
(def report {:passed 15 :cached 4 :failed 1})
(+ (- (report :passed) (report :cached)) (report :failed))
```

```python
report = {"passed": 15, "cached": 4, "failed": 1}
report["passed"] - report["cached"] + report["failed"]
```

```js
const report = {passed: 15, cached: 4, failed: 1};
report.passed - report.cached + report.failed
```
<!-- /book-snippet -->

## Ask an agent to run it

Look for **REPL Ready** in Projects. The `project.*` tools belong to
managed room agents, not the `;` editor. They follow the agent's own
room, even when you're looking at another one.

Have the agent search live help for `project.actions`. Give it a unique
attached folder name, not a path. In a managed Janet session, this
inspects the available actions without running anything:

```janet
(tools/project/actions "blood-kea")
```

`project.check`, `project.test` and `project.build` start immediately
without asking you. Have the agent request one action, then pass the
returned `run_id` to `project.result` in the same session. Repeat only
the result lookup while the status is `running`.

A run ID isn't a passing check. Ask for the final status and report.
If the start went unconfirmed, inspect Projects before trying again.
