# botijo-cli

`botijo` brings living avatars to your terminal. The same name always gives the same bot.

```sh
cargo install --git https://github.com/zamarrowski/botijo botijo-cli
```

From a copy of the repository, `cargo install --path rust/botijo-cli`. To try it without
installing it, write `cargo run --release -p botijo-cli --` instead of `botijo`, in the folder
`rust`.

## Meet one

```sh
botijo ada
botijo ada grace linus --state speaking
botijo ada --state love --finish plush --color grape
```

It lives where the cursor is, without clearing the screen, until you press a key. It looks at
the mouse, and you can press it. With `--still`, or if the output goes to a file, you get a
picture made of characters. `botijo help show` has all the options.

## Try everything

```sh
botijo gallery
```

All the states, finishes, shapes, colours, eyes, badges and gestures, with the keyboard or the
mouse. On leaving, it prints the command that gives the bot you ended up with.

## Put one to work

```sh
botijo run -- cargo test
```

A small bot works under the output of a command, and is glad or sad at the end. The output
scrolls as always and stays readable, questions can be answered, Ctrl+C and the other signals
reach the command, and its exit code is the one you get. So it can go in front of anything:

```sh
botijo run --quiet -- npm run build && ./deploy   # only shows the output if it fails
botijo run --bell --name ada -- make release      # calls you when it is over
```

What goes to a file or to another program goes there as always, also with `--quiet`. Without a
terminal, as in CI, it runs the command and nothing else. If the command leaves something
working in the background, that can no longer print once the command is over.

## Save one

```sh
botijo svg ada > ada.svg
botijo svg ada --animated > ada.svg     # it moves by itself, wherever an image can go
botijo png ada --size 512 -o ada.png
botijo list states
```

## Your terminal

It asks your terminal what it is and which colour it has behind the text, also over SSH and
inside of tmux. Ghostty, kitty and foot get the finest characters, and the rest get what they
are known to draw well. If something looks wrong, say what you have:

```sh
botijo ada --blocks half       # or quadrant, sextant, octant
botijo ada --colors 256        # or true, 16, none
botijo ada --background '#1a1b26'
```

Ghostty and kitty can also show real pixels, as sharp as in a web page:

```sh
botijo ada --pixels
botijo gallery --pixels
```

That sends from 4 to 20 times more, so it is not the default. In tmux it needs
`tmux set -g allow-passthrough on`.

`NO_COLOR` is respected. A bot of the usual size takes about 3 % of a core and sends from 10 to
75 kB a second, and `--fps` changes how smooth it is.
