# botijo-slint

A [botijo](https://github.com/zamarrowski/botijo) in a window made with
[Slint](https://slint.dev). It looks at the pointer and spins when you click.

```sh
cd examples/slint
cargo run --release
```

These are the lines that matter. Slint takes the pixels of a picture as they are:

```rust
fn image_of(picture: &Picture) -> Image {
    let side = picture.side();

    Image::from_rgba8_premultiplied(SharedPixelBuffer::clone_from_slice(
        picture.premultiplied(),
        side,
        side,
    ))
}
```

On each tick of a timer, the bot moves and, if its picture has changed, the page gets the new one.
When the bot has nothing left to do, the timer stops until the pointer wakes it up.

It has a workspace of its own, so Slint is only built if you come here for it.
