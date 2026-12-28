# Quick Ask

Quick Ask opens a private chat with an agent over your current work.
Press `?` while reading a room or browsing channels. It's a useful
place for a short side question, such as how to word a message for
an empty search result.

You can hide the chat as soon as you have what you need. Quick chats
live in Recent, outside the channel list and room search. Cant normally
expires them after 24 hours of inactivity. If you expect to come back
to the work over several days, you can promote the chat to a private room.

## Ask for a line of text

Close the book with `q`. Press `?` and type:

> Write a message for a search that found no matches in #garden.
> Include the room name. I have 32 columns.

Press `Enter` to send the question. The chat floats over your work
when there's space and fills a small terminal. Press `Esc` while
reading it. Your previous screen comes back, and the agent can finish
the answer while you read.

## Resize the popup

The popup starts at about two thirds of the terminal's width and
height. Drag an edge or corner, or hold `Alt+Shift` and press `←` or
`→` to make it narrower or wider. Use `↑` or `↓` with the same keys
to make it shorter or taller.

Press `Alt+M` to fill the screen or return to your previous size.
Kea remembers your size until you quit. Press `Alt+0` to restore the
default. These shortcuts work while asking, reading or writing a reply.

## Give it a try

- Press `?` to open the editor. Type a second question and press `Esc`.
  Press `?` again. The editor keeps any question you left half written.
- From the editor, press `Tab` for Recent. Pick the search question
  with `↑` or `↓` and press `Enter`. Press `i` to reply in that chat.
  Ask “What if I searched all rooms?” and compare the two messages.

## Keep working with the agent

To keep the conversation, press `P` while reading the quick chat.
Give it a name and press `Enter`. The new private room keeps the
agent and your exchange so far.

For a fresh question about the search code, `Ctrl+R` in the question
editor turns on **Include project**. The agent starts in the room's
primary folder or, if there isn't one, the directory where you launched
Kea. The host controls file access.

Once an agent starts looking through the code, you can follow its
work in a room. The next chapter shows where to find the commands
it ran and their results.
