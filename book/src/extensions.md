# Extensions & Commands

Press `:` from Home or while reading. Type to filter, then `Tab` to
complete or `↑` and `↓` to select. Press `Enter` to open the command.
Try `:help` for the available commands or `:book` for this guide. In a
message editor, a colon is just text.

## Check the room before changing it

- `:checkpoint` opens the Compaction inspector. Use `j` and `k` to
  compare agents. Opening it doesn't checkpoint anyone. `~` marks an
  estimate, which can't trigger rotation. In an eligible public room,
  `-` and `+` stage an earlier rotation cap for the room. `Enter`
  applies it; `Esc` discards an unapplied change.
- `:bounce` previews which agents can restart. `y` refreshes bundled
  room skills and requests eligible restarts. Check individual results:
  “restarting” doesn't mean ready. It leaves room prompts alone.
- `:refresh-prompts` compares room instructions with Blood Kea's
  defaults. `Enter` opens the diff. **`y` replaces stored instructions,
  including custom ones.** It doesn't restart agents.

## See what's enabled

In a room, press `,` then `5` for Extensions. `j` and `k` select a
guest, `Space` toggles it across rooms and `r` reloads preferences
and modules. Usage and Compaction start enabled. Voice is opt-in.

The three bundled guests run in a Wasm sandbox. They exchange typed
requests and replies with Kea through `kea_v3`, without WASI imports.
The host handles files, processes and microphone access. For example,
Usage can request a chart without seeing the underlying logs.

## Read usage

Press `u` in chat. Choose `1` Overview, `2` Models or `3` Sessions.
On Overview, `t` changes the time window and `m` switches between
tokens, turns and reported cost. History samples local logs, so don't
use it as an invoice. Opening Usage or pressing `r` can contact
providers through their installed command-line tools to check quota.

A provider can have several quota windows. With 62% left in one and
18% in another, which one is closest to running out? Try the same
minimum that a low-quota hook would see, without contacting a provider.

<!-- book-snippet: Find the tightest quota window -->
```janet
(min 62 18)
```

```python
min(62, 18)
```

```js
Math.min(62, 18)
```
<!-- /book-snippet -->

## Dictate, then review

Press `,` then `5` then `v` to check Voice setup. `Space` enables it;
it doesn't install anything. Once set up, return to Read mode and
press `v` to record on the machine running Kea.

Wait for your last words to appear. Press `Tab` to stop and review,
or `Esc` to cancel. **Space or Enter stops and sends** if you started
with an empty draft. With an existing draft, all three stop keys append
for review instead.
