# Board & Notes

The Board keeps a record of the room's work as chat scrolls past.
Press `b` in a room to open Overview. It shows current work and open
questions alongside decisions, such as the wording you chose for a
search across all rooms.

Notes are shared cards for work you want to come back to. A note can
ask for a search test at two terminal widths. The Ledger holds
receipts: short reports of completed work with the checks that ran.
You can compare a receipt with the original note before you mark it done.

## Read a search receipt

The steward's brief asked for 32 and 80 columns. Here's the list of
checks from a sample receipt. Press `1` then `Enter` to pick out the
checks for the narrow screen.

<!-- book-snippet: Find checks at 32 columns -->
```janet
(def checks ["32: room passed"
             "80: room passed"
             "80: all rooms passed"])
(filter (fn [c] (string/has-prefix? "32:" c)) checks)
```

```python
checks = ["32: room passed",
          "80: room passed",
          "80: all rooms passed"]
[c for c in checks if c.startswith("32:")]
```

```js
const checks = ["32: room passed",
                "80: room passed",
                "80: all rooms passed"];
checks.filter(c => c.startsWith("32:"))
```

```lua
checks = {"32: room passed",
          "80: room passed",
          "80: all rooms passed"}
local narrow = {}
for _, c in ipairs(checks) do
  if c:find("32:", 1, true) == 1 then
    narrow[#narrow + 1] = c
  end
end
return narrow
```
<!-- /book-snippet -->

Only one line starts with `32:`. It covers the single-room search.
We still need the result for all rooms at that width. A useful next
note would be “Try all rooms at 32 columns.”

## Give it a try

- Press `Ctrl+P` and change `32:` in the filter to `80:`. Run it
  again to see the pair of checks for the wider screen.
- Load the original with `Esc` then `1`. Change the last entry to
  `32: all rooms failed`. Run it again. Both checks now appear in
  the result. Read the last word of each line before closing the note.

## Pin a note to the Board

Press `Esc` then `q` to close the book. In chat press `b`. On Overview,
`Space` expands the summary and `r` refreshes it. `Tab` moves between
tabs, and `Shift+Tab` goes back. The number keys jump straight to
`1 Overview`, `2 Notes`, `3 Frictions` and `4 Ledger`.

Press `a` and write “Try all rooms at 32 columns.” `Tab` changes the
card's color. `Alt+Enter` adds a line. **Enter saves the note to the
room.** `Esc` cancels the edit.

Use the arrows or `hjkl` to move between cards. Hold `Shift` with
`hjkl` to rearrange them. Press `e` to edit a note. If someone else
saved a change while you were writing, `Ctrl+R` reloads the cards
and keeps your text as an unsaved new note.

`t` sends the selected note to Cant's small model for a new title
and tags. `T` fills missing labels across unfinished cards.

## Give a note its own subchannel

On a card in a permanent public room, press `s`. Check the hub name
and edit the suggested room name. **Enter creates a public subchannel
and posts the note to its steward.** `Esc` cancels. The new room
inherits the hub's project folders. If you're already in a subchannel,
the new one appears beside it. The original card stays on the Board.
Check the new chat before repeating an unconfirmed kickoff.

## Record what got in the way

A note says what you want to try. A friction says what slowed you
down. Suppose the room's goal is to check search at 32 columns, but
every test run resets the terminal width. Press `F` or `:frictions`
in Read mode. Press `a` and enter “Test runner resets the width.”
Use `↑` and `↓` to fill in the area, impact, goal or reference.
`Tab` cycles urgency. `Enter` saves and `Esc` cancels.

Next time it happens, select the same card with `hjkl` or the arrows.
Press `+` or `=`. The third hit turns urgency high, as does each later
hit. Use `u` to change it by hand. Open cards sort by urgency, then
hits, then newest ID. Overview shows the same leaders. `Enter` opens
all the details. Scroll with `j`, `k`, `PgUp` or `PgDn`. `Esc` returns.

If another room owns the runner, press `s` or `S` on the open card.
Choose a permanent room you've joined and press `Enter` to **draft**,
not send. Check both room names and visibility. A private source can
be shared with a public room, so remove private details before posting.
`Enter` adds a line. `Ctrl+S` posts once. Mentions are quoted. The
original stays open. If delivery is uncertain, check the destination
before sending again.

Once a rerun keeps the width, press `e` to add a reference to the
check. `x` or `Space` marks the card fixed. `d` shows or hides fixed
cards. Select a fixed card and use the same toggle to reopen it.
If the Board reports a stale edit, copy anything you need before
`Esc` discards it. Press `r` to reload and review before trying again.

The shared `room/frictions` array holds `id`, `summary`, `status`
(`open` or `fixed`), `area`, `impact`, `by` and `ref`. Older cards
without `hits` or `urgency` start at one hit and `medium`. Urgency can
also be `low` or `high`. `goal` names the affected workflow and
`seen_by` lists distinct handles. Hits count occurrences, not people.

## Send the note to the steward

From chat, `n` opens Notes and `N` opens the queue. In the queue,
mark cards with `Space` and press `Enter` to draft a message. With
no marks, you get the highlighted card. Here `Enter` adds a line
and **Ctrl+S posts to the room**, addressed to the steward.

When the reply comes in, press `b` then `4` for Ledger. Pick a receipt
with `j` or `k`. Press `Enter` for the full checks. Look for the new
result at 32 columns.

Back in Notes, `d` marks a card done. Press `D` to see completed
cards and `d` on one to reopen it. The steward looks after assigned
cards.

If the receipt also gives a time for each check, you can use the
room REPL to add them up. We'll try that first in the book.
