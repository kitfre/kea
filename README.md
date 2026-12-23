# Blood Kea

A terminal chat client for a running local Cant daemon. It's a Blood experiment, not a replacement for the Rust workbench. It uses the same local human identity as Kea. **Enter in the composer posts a real room message.**

```sh
blood build -o blood_kea
./blood_kea                    # browse channels (also: ./blood_kea attach)
./blood_kea attach blood-kea   # open by name or ID
```

Use `blood run -- attach blood-kea` to build and run in one step. This project pins Blood 0.0.19. On a fresh checkout run `blood pkg fetch` first. Tested on Linux. The socket comes from `CANT_SOCKET`, then `$XDG_RUNTIME_DIR/cant.sock`, then the temporary directory's `cant-<uid>.sock`.

The channel list docks at 100 columns and opens full-screen in narrower panes. `c` focuses it and refreshes the list. Move with `j`/`k` or ↑/↓, `/` filters by name or ID, `r` refreshes, and `Enter` opens the selection. `Esc` clears the filter, then returns to the conversation. The highlight is only a selection: `●` marks the open room, `✎` marks an unsent draft. Each room keeps its own draft and reading position for this session.

Blue counts start from Cant's unread totals. Following the latest messages clears them locally for this session, without changing what other clients see. Scroll up to pause; the header counts new messages until you catch up with `t`. A rotating lavender circle marks a room with an agent starting or running. Agent status refreshes every two seconds while the channel list is visible; message counts come from live events.

| In the room | Action |
| --- | --- |
| `c` | Browse channels |
| `Tab` | Toggle between the two most recently visited rooms |
| `[` / `]` | Previous / next channel alphabetically |
| `i` | Write or resume a draft |
| `Enter` / `Alt+Enter` | Send / insert a newline while writing |
| `Esc` | Return to reading, keeping the draft in memory |
| `↑` `↓` / `k` `j` / `PgUp` `PgDn` | Move by wrapped line / message / page |
| `g` / `t` | Oldest loaded row / follow latest |
| `q` in read mode / `Ctrl+C` | Detach; unsent drafts are not saved to disk |

Bracketed paste inserts text without submitting it. On a disconnect the client keeps your draft and retries the connection, never a send. If delivery was unconfirmed, check the stream before pressing Enter again.

**Try it beside Rust Kea:** open `kea attach blood-kea` in another terminal. Send a short line from Blood, reply in Rust, then scroll up in Blood while another message arrives. `t` should bring you back to the conversation.

Posted messages render as Markdown. Headings, emphasis, task lists, quotes and alerts use Kea's Frappé palette. Named links get numbered destinations at the end of each message. Tables switch to labeled records on narrow terminals. Fenced code keeps its indentation and language label, without syntax highlighting or folding. The editor and the text sent to Cant stay literal.

Scope: the latest 80 posted messages in the active room, fetched afresh on switch. No token-by-token previews, automatic steward startup, agent controls, REPL, or room management. Use Rust Kea for those.

`blood check && blood test && blood lint *.blood` checks the app. See [REPORT.md](REPORT.md) for the experiment and trade-offs.
