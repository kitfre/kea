# Channels & Rooms

Home is Kea's channel list. A channel is a conversation you can open.
A public room gives people and agents a shared place to work on a
project. A direct message (DM) is a private conversation between its
participants.

Each room has its own unread count. While Kea stays open, it also
remembers your draft and where you stopped reading in each room.
You can leave the question you started in `garden` half written
while you look for an answer elsewhere.

## Find rooms with unread messages

Here's a small version of the channel list. Each entry has the two
fields you saw in Welcome. Press `1` on the page, then `Enter` in
the scratch REPL.

<!-- book-snippet: Filter by unread count -->
```janet
(def rooms [{:name "garden" :unread 2}
            {:name "builds" :unread 0}
            {:name "docs" :unread 5}])
(filter (fn [r] (> (r :unread) 0)) rooms)
```

```python
rooms = [{"name": "garden", "unread": 2},
         {"name": "builds", "unread": 0},
         {"name": "docs", "unread": 5}]
[r for r in rooms if r["unread"] > 0]
```

```js
const rooms = [
  {name: "garden", unread: 2},
  {name: "builds", unread: 0},
  {name: "docs", unread: 5}
];
rooms.filter(r => r.unread > 0)
```

```lua
rooms = {
  {name = "garden", unread = 2},
  {name = "builds", unread = 0},
  {name = "docs", unread = 5},
}
local unread = {}
for _, r in ipairs(rooms) do
  if r.unread > 0 then unread[#unread + 1] = r end
end
return unread
```
<!-- /book-snippet -->

For each record, the filter compares its unread count with zero.
`garden` and `docs` pass. The result includes the whole record for
both, so you can see how much reading each room has waiting for you.

## Give it a try

- Press `Ctrl+P` to recall the example. Change the last `0` to `2`
  and run it again. Only `docs` has more than two unread messages.
- Type `rooms` and press `Enter`. Find `builds` in the original list.
  Press `Esc` then `1` to load a fresh copy. Change the unread count
  for `builds` to `1` and run it again.

## Switch rooms in Kea

Press `Esc` to return to the page and `q` to close the book. In chat,
press `c` to focus Channels. The blue numbers are unread counts.
A `✎` marks a draft. Press `/` and type part of a name or room ID.
Use the arrows to move the highlight. The `●` stays with your open
room until you press `Enter`.

In Read mode, `Tab` returns to your previous room. Try it twice to
see where you left off. `[` and `]` move through rooms alphabetically.

To start a public room, press `n` in Channels. You can leave Project
blank. If you enter an existing public name with Project blank, you
join that room.

## Search the conversation

Press `/` in Read mode and type a word from the conversation. `Tab`
switches between this room and all rooms. Press `Enter` to search.
Pick a result with `↑` or `↓` and press `Enter` to read it in place.
Drag over a few lines and press `y` to copy the text. `Esc` clears
the selection.

Try the same search in both scopes. When a search turns up empty,
what would help you remember where you looked? In Quick Ask we'll
work on wording for that message with an agent.
