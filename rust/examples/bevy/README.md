# botijo-bevy

Three [botijos](https://github.com/zamarrowski/botijo) in an app made with [Bevy](https://bevy.org).
They look at the pointer, hop when you click on them and spin when you press the space bar.

```sh
cd examples/bevy
cargo run --release
```

These are the lines that matter. Bevy wants the colours of a picture as they are, and not multiplied
by their alpha:

```rust
fn image_of(picture: &Picture) -> Image {
    let size = Extent3d { width: picture.side(), height: picture.side(), ..default() };

    Image::new(
        size,
        TextureDimension::D2,
        picture.straight(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}
```

Each bot is an entity with a `Portrait` and an `ImageNode`. A system lets time pass and, when the
picture of a bot changes, puts the new one in the place of the last. A `Sprite` takes the same image,
if your bot lives in the world of a game and not in its interface.

The app only draws while some bot is awake. A game that never stops drawing can leave out
`WinitSettings` and `RequestRedraw`.

It has a workspace of its own, so Bevy is only built if you come here for it.
