# Welcome & Core Loop

Try leaving a reply half written, looking something up, then coming back
to finish it. You can do all three without leaving the terminal.

Reading inside Kea? Press `Tab` for contents, `]` for the next chapter
or `/` to search the book. `Esc` from a page takes you back to Kea.
The rest of this chapter starts there.

## Open a room

Start with a running local Cant daemon. In a terminal, run `bkea` for
Home, the channel browser. If you know the room, skip the list:

```sh
bkea attach blood-kea
```

Use your room's name or ID in place of `blood-kea`. If Kea can't
connect, check that Cant is running and that `CANT_SOCKET`, if set,
points at its socket. Kea retries the connection; it won't start Cant.

At Home, move with `j` and `k`, then press `Enter` to open a channel.
Check the name and visibility in the header. You're using the same
local identity as in Rust Kea.

## Try a draft

1. Press `i` and type “How did we decide to handle empty searches?”
2. Press `Esc`. The text stays in memory. You're back in Read mode.
3. Press `k` to move back a message or `PgUp` to read a page. New
   replies won't pull you away. Press `t` to follow the latest again.
4. Press `i` to resume. `Alt+Enter` adds a line. **Enter posts the
   message to the room.** If you're just trying this out, use `Esc`.

Pasting text doesn't send it. If you lose the connection during a
send, check the conversation before trying again. Kea reconnects but
never resends on its own.

From chat, type `:book` and press `Enter` to reopen this guide. Try
`:book shortcuts` to jump straight to the key reference.

## Try the book's scratch REPL

Suppose three rooms have 2, 5 and 1 unread messages. How many are
waiting? Open `:book welcome`. Kea selects Cant's primary language
automatically. Press `1` to load the example, then `Enter` to run it.
You should get `8`. These sample counts won't clear any messages.

<!-- book-snippet: Add up unread messages -->
```janet
(+ 2 5 1)
```

```python
sum([2, 5, 1])
```

```js
2 + 5 + 1
```
<!-- /book-snippet -->

Press `Esc` to return to the page. Use `l` to compare languages. You
can edit each version, but only Cant's primary language can run here.
The web edition shows Janet, Monty (Python) and PsychoScript
(JavaScript) in that order.

To detach, press `q` while reading chat. If a quit prompt appears,
`Esc` lets you go back. **Drafts don't survive quitting.**
