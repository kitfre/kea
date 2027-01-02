# Shortcuts Reference

Keys follow the part of Kea that has focus. Home lists channels.
In a room, Read lets you move through chat and Write edits your draft.
Overlays have their own keys. In the book, `;` moves from the page
to the scratch REPL and `Esc` brings you back. Open this reference
with `:book shortcuts`.

## Home and Channels

```text
j / k        Select next / previous channel
↑ / ↓        Select even while filtering
/            Filter by name or ID
Enter        Open selected channel
Esc          Clear filter, then back to room
n            Create or join a public room
s            New public subchannel
h / ←        Fold a hub or move to the parent
l / →        Expand a hub
r            Refresh channels
?            Quick Ask
:            Open command line
q            Quit Kea
```

`n` starts the default steward unless the room already has one. To
join an existing room, leave the project field blank. If the steward
fails to start, the room stays open. Check the agent cards with `a`.

In Channels, `◈` marks a hub. Press `s` on a permanent public room,
enter a new name and press `Enter`. The first subchannel makes that
room a hub. From a child, `s` creates a sibling. Each gets the hub's
project folders and its own steward.

Fold a hub with `h`. In `2+5`, the hub has two unread messages and
its children have five. `[` and `]` skip folded rooms. Filtering with
`/` shows matching children under their hub. Opening one unfolds it.

The pinned `✦ ask` row opens a fresh private question each visit.
Press `Tab` for Recent (24h), then `j` / `k` and `Enter` to reopen a
topic. In a topic, `g` or `c` opens Channels (`Home` still jumps to
the top of chat). Press `P` to keep it as a permanent private room.

For a detour instead, press `?`. `Esc` returns to where you started.

## Read

```text
i            Write or resume a draft
k / j        Older / newer message
↑ / ↓        One line at a time
PgUp / PgDn  One page at a time
g / t        Top / follow new messages
p            Load older messages if available
/            Search messages (Tab for scope)
y            Copy selected text
o            Open File Peek for links in view
c            Channels
Tab          Previous room or focus File Peek split
[ / ]        Previous / next room
?            Quick Ask (Tab for Recent)
:help        Browse commands
q            Quit Kea
```

## File Peek

In Read mode, press `o` to open a file linked in a visible message.
If that message has several files, use `j` or `k` and `Enter` to pick
one. In Read or Write you can also click a file link or its footnote
once to open it directly.

```text
j / k        Scroll down / up
PgUp / PgDn  Move one page
g / G        Top / bottom
/            Search the file (Enter to find)
n / N        Next / previous match
r            Markdown / raw source
d            Toggle diff against the working copy's parent
[ / ]        Previous / next diff hunk
|            Split / floating window (120+ columns)
Tab          Switch focus between split and chat
e            Open in $VISUAL or $EDITOR
Esc / q      Close File Peek
```

## Write

```text
Enter        Send to this room
Alt+Enter    Add a line
Esc          Keep draft and read
Ctrl+X       Interrupt and send a nonempty draft
```

## Voice recording

With Voice enabled, press `v` in Read mode to start recording.

```text
Space / Enter  Send to chat, or append for review if you have a draft
Tab            Append to the draft for review
n              Save as a new room note without changing the draft
Esc            Cancel recording or transcription
```

## Board and Frictions

Press `b` in Read. Use `1` through `4`, `Tab` or `Shift+Tab` to
switch tabs. In Frictions:

```text
hjkl / arrows  Move between cards
+ / =          Count another hit (high at 3 or more)
u              Cycle low, medium, high
a / e          Add / edit (↑↓ field, Tab urgency, Enter save)
x / Space      Fix or reopen
d              Show or hide fixed cards
Enter          Details (j/k or PgUp/PgDn scroll)
s / S          Pick another room, Enter to draft, Ctrl+S to post
r              Reload
Esc            Cancel or go back
```

## Overlays and tools from Read

```text
a            Focus agent cards
A            Toggle activity display
b            Board (1 Overview, 2 Notes, 3 Frictions, 4 Ledger)
F            Frictions (also :frictions)
n / N        Notes / handoff queue
;            Room REPL (Tab completes)
f            Projects (h on a folder for Hooks)
w / :slots   Workspace slots
,            Config (4 Agents, 5 Nodes, 6 Extensions, 7 Theme)
:ext <name>  Run a local component (n next, r reset, Esc close)
u            Usage when enabled
v            Dictate with Voice enabled
```

In Agents, press `Enter` on a backup row. Use `←` or `→` to change
the driver or choose Off. Type a model ID, or use `Tab` to complete
and cycle matches (`Shift+Tab` goes back). `Enter` saves, `Esc`
cancels. For small agents, leave the model blank for the driver default.

Move past the two backup rows to Defaults. Press `Enter`
to edit the default steward handle or Quick Ask name, then `Enter`
to save. On Quick Ask color, `←`, `→` or `Enter` cycles and saves.

In Theme, press `j` or `k` to preview, `Enter` to save or `Esc` to
revert. Press `c` to create a custom theme from the preview and `r`
to reload after editing its JSON file.

With agent cards focused:

```text
j / k        Select next / previous agent
Enter        Open Activity
p            Review a permission request
x            Interrupt the selected agent
r            Follow card hint: wake, retry or refresh
n            Add an agent
m            Pick a model
R / D        Review reset / removal
s            Show or hide stopped peers
P            Prune all stopped peers in this room (y confirms, Esc cancels)
Esc          Return to chat
```

In Activity, `k` and `j` step through calls. `Enter` folds or reopens
a call. `G` follows the latest call. `Esc` returns to cards.

## Nodes

Open `:nodes` from Home or Read. Press `a` to add a node. Enter an optional
name, then use `Tab` and `Space` to change the lifetime or permissions.
No checked repos means **all pooled repos are allowed**. Press `Enter` to
generate a single-use command, then `c` to copy it. Run it on the new node,
not in chat. Keep the command private. Leave the wizard open to see it join.

Use `j` / `k` to inspect a node. `p` changes private room access, `r` edits
allowed repos, and `R` revokes the node. Confirm with `y` or cancel with
`Esc`. Use `g` to refresh and `v` to include revoked nodes.

## Workspace slots

Press `w` or `:slots` in Read, or `w` in Overview. Room shows attached
folders, including ones you can enroll. `Tab` switches to all pooled
repositories. Use `j` / `k` to select a repository or slot.

```text
+ / e        Enroll a folder / edit repo settings
X            Remove repo (p toggles pruning disk, y confirms)
n            Open Config → Nodes (also :nodes)
a            Acquire a standalone slot for 24 hours
N            Start an agent in a slot for this repo
E            Edit task (base ref only when ready to land)
Enter / d    Review diff and stat (j/k or PgUp/Dn scroll)
l / L        Land to base / choose branch or bookmark, then y
u            Release an external lease (y confirms writers stopped)
x            Discard ready or dirty work, then y
R            Reset dirty slot, then y
D            Prune idle slot, then y
c / C        Clean build caches in one idle slot / all eligible slots in a repo, then y
X            On an orphaned workspace or stale state directory, delete it after y
t            Cycle automatic idle cache pruning: Off → 1d → 3d → 7d → 30d → Off
g            Reload the pool and rescan disk usage
r            Refresh slot (reload pool on leased slots and repos)
Esc          Cancel, return from diff, or close Slots
```

The disk warning opens Slots in the desktop app. In the terminal, press `w`
from Read. Auto-prune changes the Hub-wide policy immediately; it does not
remove slots or orphaned directories. Review the size and path before
confirming a cleanup. `Esc` cancels the prompt.

For an external lease, stop **all** writers before pressing `u` then `y`.
This can make the checkout available to another writer. If the slot becomes
ready to land, review the diff before using `l` or `L`.

In forms, `Tab` moves between fields and `Enter` submits. Run commands
are JSON arrays, for example `["blood", "test"]`. In `a` → `n`, leave
**Slot task** blank for the mounted checkout or enter a task for an
isolated slot. Review while the agent is idle, ask for fixes in the
same slot, then land. If the slot changes, review again before confirming.

## Book page

```text
j / k        Scroll down / up
PgUp / PgDn  Move one page
g / G        Top / bottom
[ / ]        Previous / next chapter
/            Search the book
n / N        Next / previous match
t            Toggle Contents
|            Hide or show side REPL
Tab          Page / Contents or side REPL
Enter        Open selection in Contents
;            Focus scratch REPL
1 to 9       Load by number and focus REPL
s            Load next and focus REPL
l            Switch preview language
q / Esc      Close book from page
```

Below 84 columns the REPL fills the screen. At 84 to 99 columns it
replaces Contents. At 100 to 139 columns the page opens with the REPL
on the right. At 140 columns and up, Contents also opens on the left.

`Tab` moves between Contents and the page. With Contents hidden and
the REPL beside the page, `Tab` goes to the REPL.

## Scratch REPL

```text
Enter        Run in Cant's primary language
Alt+Enter    Add a line
Tab          Complete a name
Ctrl+P/N     Recall older / newer code
↑ / ↓        Recall in a single-line editor
PgUp / PgDn  Scroll results
Ctrl+L       Switch preview language
Ctrl+R       Review scratch reset
y / Esc      Confirm / cancel a pending reset
Esc          Focus page, keep split visible
```

## Give it a try

- On this page press `/`, type `permission` and press `Enter` to
  search the book. Use `n` to visit the next match.
- Press `;` on a book page and type `1 + 2` in Python, JavaScript or Lua,
  or `(+ 1 2)` in Janet. Press `Enter` to see `3`. Press `Esc` to
  focus the page and `q` to close the book.

Back in a room, `;` opens the room REPL. Press `Esc` to read chat
again. You can reopen a chapter directly, for example `:book repl`.
