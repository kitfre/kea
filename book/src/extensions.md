# Extensions & Commands

The smallest extension in the Kea repository is a counter. Press
`n` twice and you see `Count: 2`. Give it just eight columns and it
reads `2`. Widen the window and the label comes back. Where did the
counter keep the number?

Kea keeps it for the counter. Each time Kea calls the extension it
hands back the bytes from the last successful update. The counter
knows how to read those bytes. Kea knows when to save them.

## 1. Step the counter

The counter is a WebAssembly component. Its contract with Kea fits
in one file, `extensions/wit/kea.wit`. WIT stands for WebAssembly
Interface Types. Look at the last three lines:

```wit
world extension {
    export reducer;
}
```

A world lists what the component needs and what it offers. This one
has no host imports. It exports one interface, `reducer`, in the
package `kea:extension@0.1.0`. The interface has one function:

```wit
handle: func(req: request) -> result<reply, string>;
```

Kea sends the saved state, a hook and the size of the available
space (the viewport). The hook says whether to update the state
for an event or just draw it. In reply, the counter gives Kea the
next state, a view to draw and an effect, such as a request to show
a notice. If it can't read the state it can return an error instead.

In `extensions/guests/counter/src/lib.rs`, `wit_bindgen::generate!`
reads the WIT file and gives us a Rust trait called `Guest`.
`Counter` implements that trait. Here's the part of `handle` that
responds to events:

```rust,ignore
let mut effect = Effect::None;
match req.hook {
    Hook::Update(Event::Next) => count = count.wrapping_add(1),
    Hook::Update(Event::Reset) => {
        count = 0;
        effect = Effect::Notice("Counter reset".into());
    }
    Hook::Update(Event::GuestPolicy(sample)) => {
        count = count.wrapping_add(1);
        effect = Effect::GuestPolicy(GuestPolicyVote {
            guest: sample.available.into_iter().next(),
        });
    }
    _ => {}
}
```

The count starts at zero. `Next` adds one and `Reset` sets it back
to zero. The last arm, `_`, covers opening the counter and drawing
it again. Both leave the count alone.

Let's step through those events in the scratch REPL. We'll write
each result as a pair with the count first and the effect second.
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

```lua
function step(n, event)
  if event == "Next" then return {n + 1, false} end
  if event == "Reset" then
    return {0, {"Notice", "Counter reset"}}
  end
  return {n, false}
end
events = {"Opened", "Next", "Next", "Reset"}
n = 0
local steps = {}
for _, event in ipairs(events) do
  local pair = step(n, event)
  n = pair[1]
  steps[#steps + 1] = pair
end
return steps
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

Suppose we stop at `2`. Here's how the Rust counter uses the width
Kea sent it:

```rust,ignore
let text = if req.viewport.columns < 12 {
    count.to_string()
} else {
    format!("Count: {count}")
};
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

```lua
function view(n, columns)
  if columns < 12 then return tostring(n) end
  return "Count: " .. n
end
columns = 20
return view(2, columns)
```
<!-- /book-snippet -->

You should see `Count: 2`. Now press `Ctrl+P`, change `20` to `8`
and run it again. What happens at exactly `12`?

A resize sends `Render`. Kea uses only the view from this reply.
It keeps the bytes from the last successful update and refuses any
effect. If you resize just after `Reset`, you still see zero and
you don't get a second notice.

## 3. Read the same bytes in Python

The Rust counter reads an unsigned 64-bit number with
`u64::from_le_bytes`. It writes the next count with
`count.to_le_bytes().to_vec()`. That's eight bytes, least significant
byte first. What would the same reducer look like in Python?

Here is `extensions/examples/counter-py/counter.py`. Look for the
two places where it says `"little"`.

```python
from componentize_py_types import Err
from wit.exports.kea.extension_v0_1 import reducer as r


@r.guest
class Counter:
    def handle(self, req: r.Request) -> r.Reply:
        if req.state is not None and len(req.state) != 8:
            raise Err("invalid counter state")
        count = int.from_bytes(req.state or b"", "little")
        effect = r.Effect_None_()
        match req.hook:
            case r.Hook_Update(r.Event_Next()):
                count = (count + 1) % (1 << 64)
            case r.Hook_Update(r.Event_Reset()):
                count = 0
                effect = r.Effect_Notice("Counter reset")

        text = str(count) if req.viewport.columns < 12 else f"Count: {count}"
        return r.Reply(count.to_bytes(8, "little"), r.View(text, None, None, None), effect)
```

The decorator `@r.guest` marks the implementation of the reducer.
The names under `r` come from the same WIT file that gives Rust
its `Guest` trait. You can also use JavaScript, TypeScript, Go or C
with tools that build WebAssembly components from WIT.

## 4. Run a component

Try both counters from a shell at the root of the Kea repository.
With Blood, Rust and Cargo installed, build the Rust counter and a
small host that plays a few events for you:

```sh
rustup target add wasm32-unknown-unknown
./extensions/build.sh
./extensions/demo extensions/counter.wasm
```

For the Python counter you'll also need `uv`. Run these commands
from the same directory:

```sh
cd extensions/examples/counter-py
uvx componentize-py==0.26.0 -d ../../wit -w extension \
  componentize counter -o counter-py.wasm
../../demo counter-py.wasm
cd ../../..
```

Compare the two runs. The demo opens the counter, adds one,
narrows the viewport to eight columns and resets the count.

```text
Opened: Count: 0
Next: Count: 1
Resize: 1
Reset: Count: 0
Notice: Counter reset
```

To try the Rust counter in a room, put the finished component in
Kea's extensions directory:

```sh
mkdir -p ~/.config/kea/extensions
cp -i extensions/counter.wasm ~/.config/kea/extensions/
```

Press `Esc` in the scratch editor and `q` on the page to close the
book. In a room, press `,` then `5` for Extensions. Press `r` to
rescan, select `counter` with `j` or `k` and press `Enter`. You can
also type `:ext counter` in Read mode. The name comes from the file
without `.wasm`. Press `n` for the next number, `r` to reset and
`Esc` to close. Try copying `counter-py.wasm` into the same directory
and opening it with `:ext counter-py`. By default each time you open a
counter it starts at zero.

## Who can show a notice?

Kea checks the whole reply against the permissions it gave the
component, called `Grants`. A component from disk can ask for a
notice on an update. If it asks Kea to refresh usage instead, Kea
rejects the whole reply, including the change to the count.

You can give one disk component the **guest policy** grant. In
Extensions, press `g` on its name. Press `g` again to turn it off,
or on a different name to switch. Kea saves this choice by name
across rooms. Only choose a file you trust. The component stays
loaded so `:ext` can show its state until you reload, change the
policy or quit.

When a new session could use more than one REPL language and none
was explicitly chosen, Cant can ask Kea for a vote. The component
gets the offered languages, a fresh random seed and a flag telling
it whether the agent is a peer. It gets no room name or messages.
Cant skips private rooms for Kea.

The Rust counter counts these requests and votes for the first offer.
Open `:ext counter` to see the count. A component can also abstain.
If the policy is off, still loading or fails, Cant chooses as usual.

Kea runs components up to 64 MiB in Wasmtime. It gives each start
and each call 100 million units of fuel to spend on Wasm instructions.
The three built-ins, Usage, Compaction and Voice, import nothing and
have up to 8 MiB of linear memory each. Runtimes such as Python and
JavaScript can use WASI, the WebAssembly System Interface. Kea gives
these components up to 128 MiB and an empty WASI environment, with no
access to your files, network or environment variables. Fuel doesn't
limit the time it takes to compile a component. Run code you trust.

## Extensions in a room

In Extensions, select a built-in with `j` or `k`. `Space` turns it
on or off across rooms. Reloading with `r` also reloads preferences
and the bundled components and clears the temporary room cap.

Usage and Compaction start on. Press `u` in Read mode for Usage.
Opening it or pressing `r` can contact providers through their
command-line tools. In Overview, press `g` to cycle through Harness,
Model, Language and Channel. `t` changes the window and `m` switches
between tokens, turns and cost.

Harness and Model count local harness logs and Cant's logged LLM
calls. Language and Channel count only attributed Cant sessions and
LLM calls. Kea never adds session records to the matching harness
logs. With Tokens selected, compare turns and average tokens per
turn in the rankings when space permits.

Voice starts off. Press `v` in Extensions to
review setup. If you record with `v` in Read mode, `Tab` stops for
draft review, `n` saves a new room note without changing your draft,
and `Esc` cancels. **Space or Enter stops and sends**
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
