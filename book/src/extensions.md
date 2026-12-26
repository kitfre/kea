# Extensions & Commands

A Kea extension is a small, pure program compiled to WebAssembly
(Wasm). The simplest example in the Kea repository keeps a count.
Each time you ask for the next number it adds one. What happens to
that number when you make the terminal narrower?

Kea runs the extension as a guest in a sandbox with no imports.
The host, `bkea`, owns the terminal and handles all access to files
and the network. Between calls it keeps the guest's state as bytes.
Only the guest knows what those bytes mean.

Each call goes through a function named `kea_v3`. Kea sends the state
and the size of the available space (the viewport) in a `Request`.
A hook in that request tells the guest what to do. The `Reply` gives
Kea the next state and a view to draw. There's also a field for an
`Effect`, a typed request for the host to do something, such as show
a notice. It defaults to `None`.

## 1. Step the counter

The counter keeps one number in its `State`. The Blood function
`update` takes the current state and an event and returns a
`Transition`. We call a function like this a reducer.

```blood
@derive(bind.Pack, Copy)
struct State { count: u64 = 0 }

fn update(s: State, event: kea_ext.Event) -> kea_ext.Transition<State> {
    match event {
        .Opened => kea_ext.Transition { state: s },
        .Next => kea_ext.Transition { state: State { count: s.count + 1 } },
        .Reset => kea_ext.Transition { state: State {}, effect: .Notice("Counter reset") },
        _ => kea_ext.Transition { state: s },
    }
}
```

`State {}` starts the count at zero. `Opened` keeps the current
count and `Next` adds one. Look at the `Reset` line. Along with a
fresh `State {}`, Kea gets a `Notice` with a message to show you.

Let's run the same rules in the scratch REPL. We'll write each
`Transition` as a pair with the count first and the effect second.
Press `1` on the page, then `Enter`.

<!-- book-snippet: Step the counter -->
```janet
(defn step [n event]
  (case event
    :Next [(+ n 1) nil]
    :Reset [0 [:Notice "Counter reset"]]
    [n nil]))
(def events [:Opened :Next :Next :Reset])
(var n 0)
(seq [event :in events]
  (def pair (step n event))
  (set n (pair 0))
  pair)
```

```python
def step(n, event):
    if event == "Next":
        return n + 1, None
    if event == "Reset":
        return 0, ("Notice", "Counter reset")
    return n, None
events = ["Opened", "Next", "Next", "Reset"]
n = 0
steps = []
for event in events:
    pair = step(n, event)
    n = pair[0]
    steps.append(pair)
steps
```

```js
function step(n, event) {
  if (event === "Next") return [n + 1, null];
  if (event === "Reset") {
    return [0, ["Notice", "Counter reset"]];
  }
  return [n, null];
}
const events = ["Opened", "Next", "Next", "Reset"];
let n = 0;
events.map(event => {
  const pair = step(n, event);
  n = pair[0];
  return pair;
})
```
<!-- /book-snippet -->

Read the first number in each pair. You should see `0`, `1`, `2`
and `0`. Each count becomes the input to the next call. Only the
last pair carries a `Notice`. The scratch REPL lets us see the
request that Kea would get: show “Counter reset”.

## Give it a try

- Press `Ctrl+P` to recall the example. Add another `Next` just
  before `Reset` in the list of events. Run it again. How high does
  the count get?
- Put two `Reset` events in a row. Look at the last two pairs.
  Can the host get a notice even when the count stays the same?

## 2. Fit the view to the width

Suppose we stop at `2`. Kea tells the guest how many columns it has
for the counter. The guest can decide how to use them without asking
the terminal for its size. Here's the whole `view` function.

```blood
fn view(s: State, viewport: kea_ext.Viewport) -> kea_ext.View {
    let text = if viewport.columns < 12 { "${s.count}" } else { "Count: ${s.count}" }
    kea_ext.View { text: move text }
}
```

Let's give the counter 20 columns. Press `Esc` to return to the page,
then `2` and `Enter` to see the text of the view.

<!-- book-snippet: Fit the view to the width -->
```janet
(defn view [n columns]
  (if (< columns 12) (string n) (string "Count: " n)))
(def columns 20)
(view 2 columns)
```

```python
def view(n, columns):
    return str(n) if columns < 12 else f"Count: {n}"
columns = 20
view(2, columns)
```

```js
function view(n, columns) {
  return columns < 12 ? String(n) : `Count: ${n}`;
}
const columns = 20;
view(2, columns)
```
<!-- /book-snippet -->

You should see `Count: 2`. The test `viewport.columns < 12` tells
`view` when to leave out the label and show just the number.

## Give it a try

- Press `Ctrl+P` and change `20` to `8`. Run it again. The label
  disappears and the number stays at `2`.
- Try `12`. Is that enough room for the label? Check the comparison
  in the first line of the function body.

## 3. Put the two functions together

The last few lines of the counter give Kea a way to call it.

```blood
@export("kea_v3")
pub fn dispatch(request: [u8], mut output: [u8]) -> i32 {
    kea_ext.serve(request, mut output, State {}, update, view)
}
```

`kea_ext.serve` reads the request and unpacks the saved state. On
the first call it uses the `State {}` you see above. The hook in
the request decides which functions run.

- `Hook.Update(event)` calls `update` and passes the resulting state
  to `view`.
- `Hook.Render` calls `view` with the state Kea sent. It leaves the
  effect at `None`.

Now imagine the window gets narrower just after a `Next` takes the
count to `2`. Kea sends `Render` with the new width. The label can
disappear without another `Next`. A redraw after `Reset` works the
same way. You see the notice once.

You can read the complete program in
`extensions/examples/counter/counter.blood`. The build command is
in `extensions/README.md`.

## Extensions in a room

Compaction, Usage and Voice ship with Kea as Wasm modules. Each
exports `kea_v3`. When you open Usage it asks the host for a
`Refresh`. Compaction receives a reading of how full an agent's
context is. Its `CompactionPlan` can suggest an earlier checkpoint.

Press `Esc` in the editor and `q` on the page to close the book.
In a room, press `,` then `5` for Extensions. Choose one with `j` or
`k`. `Space` turns it on or off across rooms. `r` reloads preferences
and the bundled modules. Reloading Compaction clears the temporary
room cap.

Usage and Compaction start on. Press `u` in Read mode for Usage.
Opening it or pressing `r` can contact providers through their
command-line tools. Voice starts off. Press `v` in Extensions to
review setup. If you record with `v` in Read mode, `Tab` stops for
draft review and `Esc` cancels. **Space or Enter stops and sends**
if you started with an empty draft.

## Commands in a room

In Read mode, `:` opens the command line. With Compaction on, try
`:checkpoint` and press `Enter` to see how much context each agent
has used. When an agent reaches its limit, Cant can save a summary
and start a fresh context. This is called rotation.

If the controls are available, `-` lowers the proposed room cap and
`+` raises it. For an agent with automatic checkpoints set to 80%,
a cap of 75% brings rotation forward. An agent set to 70% keeps its
earlier limit. `Enter` applies the cap. `Esc` cancels an unapplied
change. Press `r` then `Enter` to restore the defaults.

`:bounce` previews agent restarts. Pressing `y` refreshes the room's
bundled skills and requests those restarts. With `:refresh-prompts`,
press `Enter` to review the diff. **Here `y` replaces stored
instructions. Any custom changes will be lost.**

Type `:help` to browse commands or `:book shortcuts` to look up a key.
