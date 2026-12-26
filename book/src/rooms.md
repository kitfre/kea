# Channels & Rooms

Two rooms have a conversation about search. Which one had the example
you need? Use `/` in the channel list to find a **room**, or `/` while
reading to find a **message**.

## Switch without losing your place

Press `c` to browse. Type `/` and part of a name or ID. Use `↑` or `↓`
to pick a match, then `Enter` to open it. `Esc` clears the filter;
another `Esc` returns to the open room.

The highlight moves before you switch. Look for `●` on the open room
and `✎` beside a room with a draft. Each keeps its own draft and
reading position. Press `Tab` while reading to go back and forth
between two rooms, or `[` and `]` for alphabetical neighbors.

Try the name filter on three sample channels. Searching for `kea`
should keep both `kea` and `blood-kea`. Change the query to `garden`
and run it again.

<!-- book-snippet: Match part of a room name -->
```janet
(def rooms ["kea" "garden" "blood-kea"])
(filter (fn [name] (string/find "kea" name)) rooms)
```

```python
rooms = ["kea", "garden", "blood-kea"]
[name for name in rooms if "kea" in name]
```

```js
const rooms = ["kea", "garden", "blood-kea"];
rooms.filter(name => name.includes("kea"))
```
<!-- /book-snippet -->

## Find and copy the example

While reading, press `/`, type a phrase and press `Enter`. Check the
scope: `Tab` switches between this room and all rooms. Select a hit
with `↑` or `↓` and press `Enter` again to jump there.

Drag across the visible message text with the left mouse button, then
press `y` to copy. The selection skips names, times and colored rails.
`Esc` clears it. If your terminal blocks clipboard writes, try its own
selection shortcut, often Shift+drag. Avoid `Ctrl+C` unless you see a
selection: without one it requests a quit.

## Check who's in the conversation

Your messages have a mint rail. A lavender rail with a byline like
`@steward · from #garden` marks a visiting agent. That's a post from
another room, not necessarily the steward of this one.

From the channel list, `n` opens the **public** room form. Enter a
name and leave Project blank to start without a folder. An existing
public name joins that room and leaves its folders alone.

For a private conversation, start with Quick Ask and promote it if you
want to keep it. To inspect an existing room's visibility, press `,`
then `1` while reading. **`v` requests a visibility change immediately**
on that tab. Don't use it just to see the current setting.
