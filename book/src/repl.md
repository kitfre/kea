# REPL & Modules

Cant keeps a workspace for the code you run in a REPL. A name you
define in one evaluation is available in the next. That means you can
enter the timings from a Board receipt once and try several ways to
summarize them.

The scratch REPL in this book has its own workspace. In a room, `;`
opens a separate REPL for your work there. You can try a calculation
in the book and take the useful part back to the room.

A module is a file of reusable code. A project can keep modules in
`.cant/modules/` so people working in the same checkout can load the
same helpers into their own workspaces.

## 1. Keep the timings from a receipt

Suppose the four search checks ran one after another. The receipt
gives their times in seconds. Press `1` on the page, then `Enter`.

<!-- book-snippet: Add up the check times -->
```janet
(def timings [3 11 2 8])
(+ ;timings)
```

```python
timings = [3, 11, 2, 8]
sum(timings)
```

```js
const timings = [3, 11, 2, 8];
timings.reduce((sum, n) => sum + n, 0)
```

```lua
timings = {3, 11, 2, 8}
local total = 0
for _, n in ipairs(timings) do total = total + n end
return total
```
<!-- /book-snippet -->

The checks took `24` seconds in total. Type `timings` and press
`Enter`. The name still refers to the individual times, so we can
look at the cost of each check.

## 2. Find slow checks

Let's flag a check if it takes more than five seconds. Press `Esc`
to return to the page, then `2` and `Enter` to define a helper and
try it on a pair of times.

<!-- book-snippet: Keep times over five seconds -->
```janet
(defn slow [times]
  (filter (fn [n] (> n 5)) times))
(slow [4 7])
```

```python
def slow(times):
    return [n for n in times if n > 5]
slow([4, 7])
```

```js
const slow = times => times.filter(n => n > 5);
slow([4, 7])
```

```lua
function slow(times)
  local out = {}
  for _, n in ipairs(times) do
    if n > 5 then out[#out + 1] = n end
  end
  return out
end
return slow({4, 7})
```
<!-- /book-snippet -->

`slow` is a function. Each time you call it, you supply a list and
it returns the times above the limit. In the trial pair, only `7`
qualifies. Now call it with `(slow timings)` in Janet or `slow(timings)`
in Python, JavaScript or Lua. You should see `11` and `8` from the receipt.

## Give it a try

- Press `Esc` then `2` to reload the helper. Change `5` to `10` and
  run it. The trial pair now gives an empty list. Call the helper on
  `timings` again to find the one check over ten seconds.
- Load `1` again. Change `11` to `6` and run it. Call the same helper
  on the new `timings`. You can change the data and the rule separately.

## Move between the page and scratch

On the page, `;` focuses the scratch editor. `s` loads the next
example. `1` through `9` load one by number. Loading an example
replaces the text in the editor.

- Below 84 columns, the editor fills the screen. `Esc` brings the
  page back.
- At 84 to 99 columns, Contents opens beside the page. The scratch
  REPL replaces Contents when you open it.
- At 100 to 139 columns, the page opens with the REPL on the right.
- At 140 columns and up, Contents also appears on the left.

In a split, `Esc` returns focus to the page and keeps the REPL in
view. On the page, `|` hides or shows the side REPL. `t` toggles
Contents. `Tab` moves between Contents and the page. If the REPL is
beside the page and Contents is hidden, `Tab` goes to the REPL.

In the editor, `Tab` completes a name. `Alt+Enter` adds a line.
`Ctrl+P` and `Ctrl+N` recall earlier entries, even across multiple
lines. `PgUp` and `PgDn` scroll the results. Press `Ctrl+R` to review
a scratch reset. `Esc` cancels it. A reset clears scratch definitions
and leaves your room REPL alone.

Press `l` on the page or `Ctrl+L` in the editor to compare Janet,
PsychoScript (JavaScript), Monty (Python) and Lua. Switch back to
Cant's primary language to run code.

## Work in the room

Press `Esc` in the editor and `q` on the page. In a room, press `;`
and try defining `slow` there in the language shown in the header.
`Tab` completes names here too. Input and results stay out of chat.
`Esc` returns to the conversation.

Both REPLs run as you, with access to real files. The book runs in
the directory where you launched Kea. The room uses its first attached
folder when it has one. In chat, `:lang` shows the language settings.
On a single-language host a switch can restart Cant for everyone.

## Keep a Janet helper

In a Janet workspace with module support, `(modules/list)` shows the
names already in use. Pick a fresh name, say `timing`, and use
`modules/save` to save the function as a private draft. Revision `0`
creates a draft. Later edits take the current revision.

Read it with `(modules/read "timing")`. Once you've reviewed the
source, `(import cant/timing)` loads it. After an edit, read the
new version and use `(reload cant/timing)`.

The draft lives outside the checkout and survives a REPL reset.
To share it, give `modules/promote` the name and revision you reviewed.
Promotion writes `.cant/modules/timing.janet` and removes the private
draft on success. You'll see the new file in your diff.

The next chapter shows how to attach that checkout to a room and
run the project's own checks.
