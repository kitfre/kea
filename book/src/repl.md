# REPL & Modules

The `;` key opens a different workspace depending on where you are.
Inside `:book` it's a scratch REPL. In chat it's the room REPL.
Neither posts your code to chat. Both run through Cant as you.

## Start in the book

Open `:book repl`. Kea automatically selects the daemon's primary
language. Keep it selected for both exercises. Even on a mixed Cant
host, the scratch REPL can run only that language.

Press `;` to type your own expression, or load a snippet from the page
with `s` or its number (`1`–`9`). Loading fills the editor without
running anything. The examples use sample data, but your own code can
have real effects. Scratch is a separate workspace, not a sandbox.

Three checks took 11, 5 and 8 seconds. How long would they take one
after another? Press `1` to load the first snippet, then `Enter` to
run it.

<!-- book-snippet: Add three check times -->
```janet
(def timings [11 5 8])
(+ ;timings)
```

```python
timings = [11, 5, 8]
sum(timings)
```

```js
const timings = [11, 5, 8];
timings.reduce((total, seconds) => total + seconds, 0)
```
<!-- /book-snippet -->

You should see `24`. Type just `timings` and press `Enter` again. The
name still holds all three values. Press `Esc` to return to the page.

Now press `2` and then `Enter`. If all three checks could start at
once, the last would finish after `11` seconds. Press `Ctrl+P` to
recall the code, change `8` to `14` and run it again.

<!-- book-snippet: Find the longest check -->
```janet
(max 11 5 8)
```

```python
max([11, 5, 8])
```

```js
Math.max(11, 5, 8)
```
<!-- /book-snippet -->

## Compare languages

Press `l` on a book page or `Ctrl+L` in the scratch editor to cycle
all examples through Janet, PsychoScript and Monty. You can preview
and edit the other versions, but you must switch back to the primary
language to run code. These keys don't change Cant's settings.

## Work in the room

Press `;` while reading a regular room and check the language in the
header. Code runs in the first attached folder or, without one, the
directory where you started Kea. A file write or a change to shared
room data still counts even though the result stays out of chat.

`Tab` completes names locally. `Alt+Enter` inserts a line. Use `↑` and
`↓` for single-line recall or `Ctrl+P` and `Ctrl+N` in multiline code.
`Esc` returns to chat without canceling a run.

To change Cant's language settings, run `:lang` from chat. On mixed
Cant, channel and default settings don't change the daemon's primary
language. On single-guest Cant, switching the primary can restart the
**whole daemon**. Read the scope before confirming with `y`.

## Keep a Janet helper

If your workspace supports modules, start with `(modules/list)`. Check
that the name is free, including in `.cant/modules/`. `modules/save`
writes a private draft outside the checkout. Use revision `0` to create
one, then the current revision to edit. Saving doesn't run it.

For a draft named `timing`, review `(modules/read "timing")`. Once
you trust the source, use `(import cant/timing)`. After an edit,
review it again and use `(reload cant/timing)`.

Private drafts survive a REPL reset. To share one, agree on the change,
read the draft again and pass its name and reviewed revision to
`modules/promote`. That writes `.cant/modules/timing.janet` and removes
the private draft on success. It won't overwrite an existing file or
commit the new one. Review the diff as you would any other shared code.
