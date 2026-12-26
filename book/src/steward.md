# Working with a Steward & Peers

Suppose a search for a missing word leaves you staring at an empty
panel. You want the panel to say which rooms it searched. Start by
asking one person to own the result.

Press `a` to see who's here. If there's no steward, `n` on the cards
opens Add Agent. Use `←` or `→` to choose a driver, `Tab` to reach the
role, choose `steward`, then `Tab` to the optional handle. `Enter`
starts the agent. Back in chat, try a brief like this:

> Show the search scope when there are no matches. Keep the current
> keys. Show me the result in an 80-column terminal before landing.

## Give each edit one owner

A steward can handle a small fix directly. If the work splits neatly,
ask the steward to delegate. For example, one peer owns the empty-state
text in the view. A second owns the terminal test. They agree on the
wording before editing. The steward owns integration and runs the build
and tests once both changes are in place.

Under Kea's default room instructions, peers usually work in the same
checkout. Different handles don't give them different copies of a file.
If both changes need the same function, give it to one peer and ask
the other to review instead.

## Follow the work without chasing replies

Peers publish status and results under their handles. The steward
watches for questions and blockers, then brings decisions back to chat.
Press `b` to read Overview. The room digest records the goal, decisions
and open questions. Look in Ledger for a receipt with the actual checks
and anything still unverified.

For this change, ask a reviewer to try the same missing word in **this
room** and **all rooms**. A passing build can't tell you whether the two
screens look different. If the receipt only says “build passed”, the
terminal check is still open.

Review the combined diff and evidence before giving explicit approval
to land. A peer marked done means the peer finished its brief. It
doesn't mean the change landed or that anyone pushed it.
