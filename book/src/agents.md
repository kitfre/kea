# Agents & Activity

A card says “Run blood test”. Did the tests pass? That's the name of
the request. Open the call to find out what came back.

Press `a` while reading. Permission requests come first, busy agents
next, stopped agents last. Use `j` and `k` to select a card. If you'd
rather watch while reading chat, `A` toggles the sidebar on wide
terminals or compact activity below 100 columns.

## Read the evidence

Press `Enter` on a card for Activity. The latest tool call opens first.
Use `k` for an older call, `j` for a newer one, `Enter` to fold or open
it and `PgUp` or `PgDn` to scroll through its code and output. Press `G`
to follow live calls again. `Esc` returns to the cards.

While an agent is thinking you may just see **Working**. Kea shows
public progress and recent tool calls, not private thoughts. Cant can
truncate output. If the test total is missing, ask for it.

## Respond to a card

- **Permission:** `p` opens the amber card's request. Use `[` and `]`
  for other requests from that agent. Read the details, choose with
  `j` or `k`, then `Enter` to review and `y` to answer. `Esc` backs
  out. The harness decides which choices are available.
- **Interrupt:** `x` interrupts the selected agent. It can't undo a
  file write or a message that already went out.
- **Resume:** `r` wakes a hibernated agent or one in error. On an
  interrupted session it **retries the turn**. Check what ran first.
  On other cards, including Stopped, `r` refreshes history.

## Switch tools without losing the room

On an idle card, press `m`. The fuzzy picker searches models, providers
and harnesses together. Try `agy gem` and move with `↑` or `↓`. `Enter`
switches models on the same harness. A different harness starts a new
native conversation under the same room identity. Review that handoff
and press `y` to accept or `Esc` to go back.

For newer REPL tools, press `U` on an idle or hibernated Janet agent.
Review the workspace and warnings before pressing `y`. Close live PTYs
and save any pinned data elsewhere first. Upgrade parks the original
workspace; `U` again offers Restore. Definitions stay on their own side.

## Reset or remove?

`R` reviews a reset of one agent. Confirming clears its local history,
context and watches and puts it to sleep. `D` reviews permanent removal
of an idle or resumable peer, including its history and bindings outside
`room/`. Both leave room chat and Notes intact. Check the handle before
pressing `y`: neither operation has an undo.
