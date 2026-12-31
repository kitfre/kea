# Working with a Steward & Peers

A steward is the agent you ask to coordinate work in a room. You
describe the change you want and how you'll judge it. The steward
can do a small edit directly or give parts of the work to other
agents called peers.

Peers usually share a checkout. For the search change, the steward
could give one peer the file that draws the message and another the
test file. Each file has one owner. Once both edits are ready, the
steward can ask a peer who wrote neither file for an independent review.

Cant gives the room a shared place to store named values. A peer can
publish progress under its own name, such as `search/status`. The
steward can watch that value. Cant sends an update when it changes,
so the steward can work between updates without polling the peer.

## Learn from repeated friction

Before planning, check `F` or `:frictions` for frequent or urgent
obstacles to this room's goal. Peers include a `frictions` list in
`<handle>/result` rather than racing to edit `room/frictions`. The
steward records those reports alongside its own, using the binding
revision to guard each update. Re-read on conflict or if a write
isn't confirmed. When using the `board/friction` tool, pass that
revision as `expected_rev` (zero only for an absent binding), the
card's ID and summary, the new hit total and any additional handles.
The tool records the caller as `by`.

For example, two peers may have to resize the same test terminal.
Record the first report with its author, goal and impact. Count the
second occurrence on that card and add the new handle to `seen_by`.
The third hit raises urgency to `high`. Propose a change, such as
preserving the test width, and get agreement before changing the
workflow. Verify it on the next run. Mark the card `fixed` with a
`ref` to that check so the next team can see what worked.

## Follow a handoff

Here a peer starts work, proposes wording and later asks which room
name to show. After each reply it resumes work. Press `1` then `Enter`
to see which updates need a decision along the way.

<!-- book-snippet: Find the peer's requests -->
```janet
(def updates ["active" "proposal" "active"
              "question" "active" "done"])
(filter (fn [s] (or (= s "proposal")
                    (= s "question"))) updates)
```

```python
updates = ["active", "proposal", "active",
           "question", "active", "done"]
[s for s in updates if s in ("proposal", "question")]
```

```js
const updates = ["active", "proposal", "active",
                 "question", "active", "done"];
updates.filter(s => s === "proposal" ||
                    s === "question")
```

```lua
updates = {"active", "proposal", "active",
           "question", "active", "done"}
local requests = {}
for _, s in ipairs(updates) do
  if s == "proposal" or s == "question" then
    requests[#requests + 1] = s
  end
end
return requests
```
<!-- /book-snippet -->

The filter keeps `proposal` and `question` in the order they arrived.
A proposal gives the steward an option to review. A question might
need your input: “When I search all rooms, should I name the room I
started in?” At `done` the steward can read the peer's result and
review the checks it ran.

## Give it a try

- Type `updates` and press `Enter`. Find the two points where the
  peer went back to `active` after a reply.
- Recall the example with `Ctrl+P` twice. Replace `proposal` in the
  filter with `done`. Run it to see the updates you'd get if you
  wanted questions and a final handoff.

## Give a steward a brief

Press `Esc` then `q` to close the book. In a room, press `a` to see
who's here. If you need a steward, press `n` on the cards. Pick a
driver (the program that runs the agent) with `←` or `→`. Press
`Tab` to move to the role and choose `steward`.
`Tab` takes you to the optional handle. `Enter` starts the agent.

Back in chat, press `i` to draft a request. For example:

> When a search comes up empty, show where I searched. Keep the
> current keys. Show me the result for one room and for all rooms
> at 32 and 80 columns. Ask an independent peer to review the change.
> Wait for my approval before you land it.

**Enter sends the brief.** To keep it as a draft, press `Esc`.

Press `b` in chat to see the room's work and open questions. Once
you've decided how to label an all-room search, ask the steward to
record the decision on the Board. That's also where you'll find the
results for both widths.
