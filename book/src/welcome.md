# Welcome & Core Loop

Kea is a terminal workbench where you and coding agents work together
in rooms. A room is a conversation about a project. You can describe
a change in chat and follow along as an agent edits the code and
runs the tests.

Cant is the local daemon behind Kea. It keeps the room history and
runs the agents' sessions. It also gives you live REPL workspaces.
A REPL reads a few lines of code at a time and prints the result.
The workspace holds the names you define between runs.

This book is an interactive walkthrough. In Kea, type `:book` and
press `Enter` to open it. The book has its own scratch
REPL, separate from your rooms. At 100 columns or more it opens to
the right of the page. On smaller screens it appears when you load
an example.

## Your first expression in the scratch REPL

Imagine a room called `garden` with two unread messages. We'll give
that pair of facts a name so we can look them up again. Press `1`
on the page to load the example into the editor. Press `Enter` to run it.

<!-- book-snippet: Remember a room -->
```janet
(def room {:name "garden" :unread 2})
room
```

```python
room = {"name": "garden", "unread": 2}; room
```

```js
const room = {name: "garden", unread: 2};
room
```

```lua
garden = {name = "garden", unread = 2}
return garden
```
<!-- /book-snippet -->

The first part gives the name `room` to a record. The last word
asks Cant for its value. You should see both fields in the result.
Now type just `room` and press `Enter`. Cant kept that name in the
workspace after the editor cleared.

## Give it a try

- Read one field. Type `(room :unread)` in Janet, `room["unread"]`
  in Python, `room.unread` in JavaScript or `garden.unread` in Lua
  (where `room` is reserved for the Room Env). Press `Enter` to see `2`.
- Press `Esc` to return to the page. Press `1` again, change `2` to
  `5` and run it. Read the field again to see the new count.
- Type `rooom` and press `Enter`. After the error, run `room` again.
  The name you defined earlier still works.

The web edition shows all four languages. Kea shows Cant's primary
language first. Press `Esc` in the editor and `l` on the page to
preview the other versions. Switch back to the primary language to run
code. On the page, `]` opens the next chapter, Channels & Rooms.

## Leave a draft in a room

From a shell, run `kea` with Cant running locally to open Home.
You can also go straight to
a room by name or ID, for example `kea attach garden`.

If you're in the book, press `q` on the page to close it. At Home,
pick a channel with `j` or `k` and press `Enter`. You start in Read
mode, where you can move through the messages with `j` and `k`.

Press `i` to write. Type “Where did we discuss search?” and press
`Esc` to leave the question in your draft. Read back with `k` or
`PgUp`. Kea holds your place as new messages arrive. Press `t` to
follow the conversation again.

Press `i` to resume your question. `Alt+Enter` adds a line.
**Enter posts to the room.** If the connection drops during a send,
look for your message when Kea reconnects before you send it again.

In Read mode, `q` quits Kea. Drafts live in memory, so copy any words
you want to keep before quitting.
