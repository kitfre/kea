# Building a room in Blood

**Verdict: keep the experiment.** I would use this client to read and write in an existing room. I would not start translating the rest of Kea yet. The most revealing next experiment is to make an in-progress reply grow while the reader scrolls and composes. That's where this architecture and the language will have to earn their keep.

## What actually worked

I ran the installed Rust Kea and the Blood binary in separate pseudo-terminals, pointed both at an isolated Cant daemon, and opened the same room by name and ID. Blood sent “Brought you some tea.” Rust displayed it and replied “The kettle is still warm.” Blood displayed the reply. I checked the daemon's history for exactly the opening line and those two messages. Both clients detached cleanly. This exercised the real wire protocol, not a mock or a Rust bridge.

The side-by-side run was also a design review. My first version used a permanent input box, right-aligned times and a READ/WRITE badge. It looked like a generic chat app. Rust Kea's more distinctive choices were cheap: put the time beside the author, indent the body, and collapse the editor into a rule when reading. The final version keeps those details and Kea's Frappé colors without reproducing all its navigation.

I also exercised a 47-column terminal, a second sender, multiline paste, resize, paused scrollback and return to live. In a private test room I stopped the test daemon with a draft open, tried to send, restarted the daemon with its original data directory, and verified that the draft survived and nothing posted until an explicit retry. All test rooms were temporary. The four checked-in Blood tests cover the parts most likely to change silently: frame boundaries, wire identity/escaping, the draft lifecycle, and reading position across replacement and reflow. The live terminal checks were separate experiments, not part of `blood test`.

## The shape of the system

The app is 513 lines of Blood across five files, excluding tests and the manifest. That number describes a small client sitting on a substantial terminal library and an existing daemon, not a like-for-like comparison with Rust Kea.

- `cant.blood` speaks newline-delimited JSON over Unix sockets. Tagged request and reply enums name only the pieces of Cant we use. The initial read resolves the target; later reads and sends use the room ID.
- `main.blood` waits on terminal input and the subscription descriptor together. A dropped connection ends the lifetime of one descriptor, not the screen. During retry, a deadline takes the descriptor's place.
- `room.blood` interprets keys and returns intentions. An Enter key asks to send. Only a matching acknowledgement clears the draft.
- `stream.blood` remembers a message sequence and text offset rather than a screen row. The distinction matters when a resize or a new message shifts everything above you.
- `ui.blood` turns the current state into a retained terminal frame. The editor and terminal decoder come from Blood's own packages.

The decision that removed the most code: **an event tells us to read again; it is not another copy of the message.** A subscription acknowledgement also triggers a read, covering the gap after the initial fetch. The send result, live event and recent history never have to negotiate which duplicate to keep. Because history is bounded, this is a good trade for a chat room. It would be a poor trade for every token of a long reply.

## What learning Blood felt like

The best part for an agent was being able to ask the installed compiler precise questions. `blood guide std` gave me the vocabulary, `blood map --sig 'std.os.*'` exposed the actual methods, and `blood show terminal.WakeChannel.wait_host` explained how the extra descriptor and resize signals work. That last discovery let me delete a 120 ms polling loop. The idle client now sleeps until something happens. This was much more useful than generating plausible APIs from memory.

The type system improved the code most at the boundaries. I started with interpolated JSON and cursor lookups. `@derive(std.Json)` and a `type` tag let me replace that with enums even though Cant mixes snake_case requests and camelCase message fields. Linear descriptors made the connection lifetime visible: `errdefer` closes a failed subscription setup; on success ownership moves to the loop, which closes it with `defer`. The draft lives outside that scope. The reconnection test demonstrated why that distinction matters.

The friction was real, too. The installed documentation for `Fd` implied its raw field was readable, but the checker refused it. `fd.borrow().raw_fd()` was the working route. A slice of a borrowed line could not escape into the row cache; the compiler suggested a clone, while `.to_owned()` on that expression was rejected. I chose owned wrapped rows for clarity. I would measure allocations before keeping that design for frequent streaming updates. The host loop also has long `needs` lists. They're informative at the I/O boundary but less elegant when passed through several functions. There is no `blood fmt` in this release.

One local warm-store sample after a small type annotation change: `blood check` took 0.35 s, `blood test` 0.22 s (two executed, two cached), and the native development build 0.89 s. The binary was about 1.1 MiB. An unchanged check took 0.01 s in a separate run. These are observations, not a benchmark or evidence that Blood beats Rust. What mattered during iteration was how little it cost to check a guess and discard it.

## Where I'd push next

The quiet-room experience is convincing. The busiest path is still synchronous: a history read or a send can hold up typing if Cant is slow. A fresh snapshot also rewraps the loaded window. Before adding another screen, I'd try one growing reply, an anchored reader and a live draft at 47 columns. If typing stalls, move the socket work off the input path. If the reader jumps, improve the anchor model. If neither happens, keep the simpler architecture. The result of this experiment is a reason to try that next slice, not a mandate to rewrite the workbench.
