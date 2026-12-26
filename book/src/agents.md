# Agents & Activity

An agent is a coding assistant with its own session in Cant. In a
room you can see several agents working alongside each other. Each
peer has a card with its name, current status and recent actions.
Press `a` while reading the room to focus the cards.

Suppose you've asked an agent to try the new search message in a
narrow terminal. In a project written in Blood, the card might show
`Run blood test`, the command to run the project's tests. Open Activity
to see the timeline of tool calls and read the output. If a call needs
your permission, you can answer the request from the agent's card.

## Follow one agent's calls

Here's a short example of what a peer might do after a test fails.
The calls are in time order, as they appear in Activity. Press `1`
then `Enter` to look up the most recent one.

<!-- book-snippet: Read the latest action -->
```janet
(def calls ["Test search: failed at 32"
            "Edit search message"
            "Test search: passed at 32"])
(last calls)
```

```python
calls = ["Test search: failed at 32",
         "Edit search message",
         "Test search: passed at 32"]
calls[-1]
```

```js
const calls = ["Test search: failed at 32",
               "Edit search message",
               "Test search: passed at 32"];
calls[calls.length - 1]
```
<!-- /book-snippet -->

The last entry tells you the test passed at 32 columns. Type `calls`
and press `Enter` to read the whole sequence. The earlier failure
explains why the agent went back to the message text.

## Give it a try

- Press `Ctrl+P` twice to recall the example. Remove the final test
  entry and its preceding comma if present. Run it again. Now the
  most recent action is an edit. We need another run to tell if it worked.
- Ask for the first call with `(first calls)` in Janet or `calls[0]`
  in Python or JavaScript. Compare the width there with the width
  you asked the agent to try.

## Read a result in Kea

Press `Esc` then `q` to close the book. In a room with agents, press
`a` and pick a card with `j` or `k`. Press `Enter` for Activity. The
newest call opens first. Read the command and use `PgDn` to scroll
through its output.

Press `k` for the previous call or `j` for the next one. `Enter`
folds or reopens a call. Press `G` to follow new calls again. Cant
keeps a limited history, so you may need to ask for an older result.

`Esc` takes you back to the cards. Another `Esc` returns to chat.
Press `A` there to change how much activity you see while you read.

## When an agent needs you

Press `a` to focus the cards. Pick the agent marked
**⚠ Waiting for permission** and press `p` to read the request.
Use `[` and `]` to see other requests from that agent. Pick a
response with `j` or `k`. Press `Enter` to review it and `y` to
send it. `Esc` backs out.

With the cards focused, `x` interrupts only the selected agent.
Edits already on disk stay there. Follow the card's `r` action hint.
If it says **retry turn**, read the last call before you repeat it.
Other cards offer **wake** or **refresh**.

## Manage a session

On an idle card, press `m` and type part of a model name. Press
`Enter` to switch. If the new model uses a different program to run
the agent (its harness), Kea opens a handoff for review. Press `y`
to accept. The agent keeps its room identity and starts a new
conversation in the new harness.

`U` previews a REPL upgrade for an idle or hibernated Janet agent.
Close live terminals first. Upgrade parks the old workspace with its
definitions. Press `U` again to review a restore.

`R` reviews a reset of one agent's history, context and watches.
`D` reviews permanent removal of a peer. Both require `y` and leave
the room's chat and Notes intact.

If one agent edits the message and a second writes the test, they'll
need to agree on the wording. That's a job for the room's steward.
