# Board & Notes

Press `b` to catch up without scrolling back through chat. `Tab` and
`Shift+Tab` move between tabs, or jump straight to `1` Overview,
`2` Notes or `3` Ledger. Switch from the cards, not a note editor.

## Read the room

Overview shows the current direction, work in progress, decisions,
open questions, frictions and the three newest receipts. Press `Space`
for more detail or `Enter` to go to Ledger. Use `r` to refresh.

## Capture a loose end

Press `n` from chat to open Notes directly. Try `a` and write “Check
how the empty search looks at 80 columns.” `Alt+Enter` adds a line and
`Tab` changes color. **Enter saves to the shared room**, not a private
draft. `Esc` cancels.

- Use the arrows or `hjkl` to move. `HJKL` reorders cards.
- `e` edits, `c` changes color and `d` marks a card done or reopens it.
  Press `D` to reveal completed cards. Assigned work stays under
  steward control.
- If the room changed during an edit, `Ctrl+R` reloads and keeps your
  text as an unsaved **new** note. Check for duplicates before saving.

Saving doesn't call a model. For help organizing cards, `t` generates
or replaces the selected title and tags. `T` fills missing labels on
unfinished cards. Both send note text to Cant's small model. `Esc`
discards a batch before it saves; a request may still finish.

Try the default card filter on three sample notes. It should keep the
queued and assigned cards, even though only one is ready to hand off.

<!-- book-snippet: Hide completed notes -->
```janet
(def states ["queued" "done" "assigned"])
(filter (fn [state] (not= state "done")) states)
```

```python
states = ["queued", "done", "assigned"]
[state for state in states if state != "done"]
```

```js
const states = ["queued", "done", "assigned"];
states.filter(state => state !== "done")
```
<!-- /book-snippet -->

## Hand it off

Press `N` for queued and pending notes. Mark cards with `Space`, then
press `Enter` to draft a handoff in room order. With no marks, you get
just the highlighted card.

Here `Enter` adds a line. **Ctrl+S posts to the room**, addressed to
the steward. Other mentions won't wake peers. Posting doesn't mark
the cards done.

## Check the receipt

Open Ledger with `3` from Overview. Use `j` or `k` to pick a receipt,
`Enter` for its summary, verdict and checks, then `Esc` for the list.
Reading a receipt never runs the checks again. Mark the note done once
the result answers the original question.
