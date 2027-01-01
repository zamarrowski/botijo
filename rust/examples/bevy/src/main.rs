//! Three bots in an app made with Bevy. They look at the pointer, hop when you
//! click on them and spin when you press the space bar.
//!
//! ```sh
//! cargo run --release
//! ```

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    ui::RelativeCursorPosition,
    window::RequestRedraw,
    winit::WinitSettings,
};
use botijo::{Gesture, Options, Picture, Portrait};

/// Width and height of each bot, in logical pixels.
const SIZE: f32 = 200.0;

/// A living bot. Its entity also has the node that shows it.
#[derive(Component)]
struct Actor(Portrait);

fn main() {
    let window = Window { title: "botijo".to_owned(), resolution: (960, 480).into(), ..default() };

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }))
        .insert_resource(ClearColor(Color::srgb_u8(252, 251, 247)))
        // Draws only when something changes. A game, which never stops, does not need it.
        .insert_resource(WinitSettings::desktop_app())
        .add_systems(Startup, enter)
        .add_systems(Update, (feel, live).chain())
        .run();
}

/// Turns a picture of botijo into one of Bevy, which wants the colours as they
/// are and not multiplied by their alpha.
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

fn enter(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn(Camera2d);

    let row = commands
        .spawn(Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceEvenly,
            ..default()
        })
        .id();

    for name in ["ada", "bob", "cleo"] {
        let options = Options::new(name).size(SIZE.into()).follow(true).interactive(true);

        commands.spawn((
            ChildOf(row),
            // Jumps leave the canvas of a bot, so its picture has some room around.
            Actor(Portrait::new(options).margin(0.3)),
            ImageNode::new(images.add(Image::default())),
            RelativeCursorPosition::default(),
        ));
    }
}

/// Tells the bots what the pointer does.
fn feel(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut actors: Query<(&mut Actor, &ComputedNode, &RelativeCursorPosition)>,
) {
    for (mut actor, node, pointer) in &mut actors {
        let bot = actor.0.bot_mut();
        let side = node.size().x * node.inverse_scale_factor();

        // Bevy counts from the middle and in sides of the picture, and a bot in logical
        // pixels from its top left corner.
        bot.set_pointer(
            pointer.normalized.map(|at| (at * side + SIZE / 2.0).as_dvec2().to_array()),
        );

        if buttons.just_pressed(MouseButton::Left) {
            bot.press();
        }

        if buttons.just_released(MouseButton::Left) {
            bot.release();
        }

        if keys.just_pressed(KeyCode::Space) {
            bot.play(Gesture::Spin);
        }
    }
}

/// Lets time pass for the bots, and shows those that have changed.
fn live(
    time: Res<Time>,
    window: Single<&Window>,
    mut redraws: MessageWriter<RequestRedraw>,
    mut images: ResMut<Assets<Image>>,
    mut actors: Query<(&mut Actor, &mut Node, &ImageNode)>,
) -> Result {
    let density = window.scale_factor();
    // After a rest, they go on from where they were.
    let seconds = time.delta_secs_f64().min(0.05);

    for (mut actor, mut node, shown) in &mut actors {
        if actor.0.advance(seconds) {
            redraws.write(RequestRedraw);
        }

        if let Some(picture) = actor.0.paint((SIZE * density).round() as u32) {
            let [side, margin] =
                [picture.side(), picture.margin()].map(|pixels| px(pixels as f32 / density));

            // The bot only takes its canvas, whatever room its picture has around.
            (node.width, node.height, node.margin) = (side, side, (-margin).all());
            images.insert(&shown.image, image_of(picture))?;
        }
    }

    Ok(())
}
