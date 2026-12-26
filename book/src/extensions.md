# Extensions & Commands

A command gives you a way to ask Kea for a feature by name. Press `:`
at Home or in a room to open the command line. You've already used
`:book`. In a room, `:checkpoint` shows how much of its working
context each agent has used. `:bounce` previews agent
restarts. `:refresh-prompts` compares the room's instructions with
Kea's defaults.

Some commands use extensions, small programs that add behavior to
Kea. The Compaction extension helps Cant decide when to give an
agent a fresh context. Kea ships it as a WebAssembly (Wasm) module,
alongside Usage and Voice.

Kea can reload its bundled modules while it's running. The Janet hooks
from Projects are hot-loaded from your own file. Edit a rule and press
`r` in the active Hooks panel to try it.

## Choose when to start fresh

As a conversation grows, Cant can save a summary called a checkpoint
and start a fresh context for the agent. Suppose the agent normally
starts fresh at 80% full. The room asks for an earlier checkpoint at
75%. Press `1` then `Enter` to compare the two limits.

<!-- book-snippet: Pick the earlier checkpoint -->
```janet
(def normal 80)
(def cap 75)
(min normal cap)
```

```python
normal = 80
cap = 75
min(normal, cap)
```

```js
const normal = 80;
const cap = 75;
Math.min(normal, cap)
```
<!-- /book-snippet -->

The result is `75`. For an agent with automatic checkpoints enabled,
the lower limit wins. A `~` in the inspector marks an estimate. Cant
needs an exact reading at the end of a turn to act on the cap.

## Give it a try

- Press `Ctrl+P` and change `80` to `70`. This agent already starts
  fresh earlier than the room asks. Its limit stays at `70`.
- Load the original with `Esc` then `1`. Raise the cap to `90` and
  run it. The room can bring a checkpoint forward. The agent's own
  setting still determines how late it can happen.

## Inspect a room

Press `Esc` then `q` to close the book. In a room type `:checkpoint`
and press `Enter`. Use `j` and `k` to compare agents. Opening the
inspector leaves their work alone.

If controls are available, use `-` or `+` to adjust how soon you
want Cant to start a fresh context. Each step changes the proposed
room cap by five percentage points. `Enter` applies it to eligible
agents in this room. `Esc` cancels an unapplied change. To restore
Cant's defaults, press `r` then `Enter`.

For `:bounce`, `y` refreshes the bundled room skills and requests the
restarts shown in the preview. For `:refresh-prompts`, `Enter` opens
the diff. **Here `y` replaces stored instructions. Any custom changes
will be lost.**

## Browse extensions

Press `,` then `5` in a room. Select an extension with `j` or `k`.
`Space` switches it on or off across rooms. `r` reloads preferences
and the embedded modules. Reloading Compaction clears the temporary
room cap.

Usage and Compaction start on. In chat, press `u` for Usage. Opening
it or pressing `r` can contact providers through their command-line
tools. On Overview, `t` changes the time window. Press `3` for Sessions.
Select one with `j` or `k` and press `Enter` to visit its room.

Voice is optional. Press `v` in Extensions to see what it needs.
Once it's set up and enabled, press `v` in Read mode to record. `Tab`
stops recording for draft review. `Esc` cancels. **Space or Enter
stops and sends** if you started with an empty draft.

To find a command, type `:help` in a room. To look up a key, type
`:book shortcuts`.
