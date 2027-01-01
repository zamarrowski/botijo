//! Bots in an app that has no window.

use std::time::Duration;

use botijo_egui::{Animate, Botijo, Gesture, ResponseExt as _, Shape, State};
use egui::{
    Color32, Context, Event, FullOutput, Id, Modifiers, PointerButton, Pos2, RawInput, Rect,
    Response, Sense, TextureId, Ui, Vec2, ViewportId, ViewportInfo, epaint::Shape as Painted, pos2,
    vec2,
};

const FRAME: f64 = 1.0 / 60.0;
const WINDOW: Rect = Rect::from_min_max(Pos2::ZERO, pos2(800.0, 600.0));

/// An app that runs by hand, one frame at a time.
#[derive(Default)]
struct App {
    ctx: Context,
    time: f64,
    scale: Option<f32>,
}

/// What comes out of a frame, as far as bots go.
struct Frame {
    /// How long until the app wants to draw again.
    rest: Duration,
    /// Each picture that was sent, and whether it replaces another one.
    sent: Vec<(bool, [usize; 2], Vec<Color32>)>,
    /// Where each picture was painted, in points.
    painted: Vec<Rect>,
}

impl Frame {
    fn of(output: FullOutput) -> Self {
        let FullOutput { mut textures_delta, shapes, viewport_output, .. } = output;
        let rest = viewport_output[&ViewportId::ROOT].repaint_delay;
        let sent = textures_delta
            .set
            .iter()
            .filter(|(id, _)| **id != TextureId::default())
            .flat_map(|(_, deltas)| deltas)
            .map(|delta| {
                let egui::ImageData::Color(image) = &delta.image;

                (delta.pos.is_some(), image.resolution(), image.pixels().to_vec())
            })
            .collect();
        let painted = shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Painted::Mesh(mesh) if mesh.texture_id != TextureId::default() => {
                    Some(mesh.calc_bounds())
                }
                _ => None,
            })
            .collect();

        textures_delta.clear();
        Self { rest, sent, painted }
    }

    fn picture(&self) -> &[Color32] {
        &self.sent.last().expect("a new picture").2
    }

    fn is_resting(&self) -> bool {
        self.rest > Duration::from_secs(1)
    }
}

impl App {
    fn at_scale(scale: f32) -> Self {
        Self { scale: Some(scale), ..Self::default() }
    }

    fn input(&mut self, events: Vec<Event>) -> RawInput {
        let mut input = RawInput {
            screen_rect: Some(WINDOW),
            time: Some(self.time),
            events,
            ..RawInput::default()
        };

        if let Some(info) = input.viewports.get_mut(&ViewportId::ROOT) {
            info.native_pixels_per_point = self.scale;
        }

        self.time += FRAME;
        input
    }

    fn frame(&mut self, events: Vec<Event>, ui: impl FnMut(&mut Ui)) -> Frame {
        let input = self.input(events);

        Frame::of(self.ctx.run_ui(input, ui))
    }

    /// Shows a bot for that many frames and returns the last one.
    fn show(&mut self, frames: usize, bot: &Botijo) -> Frame {
        let mut show = || self.frame(Vec::new(), |ui| _ = ui.add(bot.clone()));

        (1..frames).for_each(|_| _ = show());
        show()
    }

    fn textures(&self) -> usize {
        self.ctx.tex_manager().read().num_allocated() - 1
    }
}

fn press(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn calm(name: &str) -> Botijo {
    Botijo::new(name).animate(Animate::Hover)
}

/// How much of a picture is covered, in pixels.
fn area(picture: &[Color32]) -> usize {
    picture.iter().filter(|pixel| pixel.a() > 127).count()
}

/// How tall a bot is in a picture, in pixels.
fn height(picture: &[Color32]) -> usize {
    let rows = picture.chunks(picture.len().isqrt());

    rows.filter(|row| row.iter().any(|pixel| pixel.a() > 127)).count()
}

/// The average place of the darkest pixels, which are the eyes of a pale bot.
fn eyes(picture: &[Color32]) -> Vec2 {
    let side = picture.len().isqrt();
    let dark: Vec<Vec2> = picture
        .iter()
        .enumerate()
        .filter(|(_, pixel)| pixel.a() == 255 && pixel.r() < 80)
        .map(|(at, _)| vec2((at % side) as f32, (at / side) as f32))
        .collect();

    dark.iter().fold(Vec2::ZERO, |sum, place| sum + *place) / dark.len() as f32
}

#[test]
fn should_take_only_its_canvas_in_the_layout() {
    let mut app = App::default();
    let mut rects = Vec::new();
    let frame = app.frame(Vec::new(), |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        rects.push(ui.add(Botijo::new("ada").size(96.0)).rect);
        rects.push(ui.add(Botijo::new("bob").size(40.0)).rect);
    });

    assert_eq!(rects[0].size(), Vec2::splat(96.0));
    assert_eq!(rects[1].top(), rects[0].bottom());
    // Almost a third of its size on each side, for jumps.
    assert!(frame.painted[0].contains_rect(rects[0].expand(28.0)));
}

#[test]
fn should_keep_its_size_in_a_layout_that_stretches_things() {
    let layouts: [fn(&mut Ui, Botijo); 4] = [
        |ui, bot| _ = ui.vertical_centered_justified(|ui| ui.add(bot)),
        |ui, bot| _ = ui.centered_and_justified(|ui| ui.add(bot)),
        |ui, bot| _ = ui.put(Rect::from_min_max(pos2(100.0, 50.0), pos2(400.0, 250.0)), bot),
        |ui, bot| _ = ui.add_sized([300.0, 200.0], bot),
    ];

    for (layout, add) in layouts.into_iter().enumerate() {
        let painted = |bot: Botijo| App::default().frame(Vec::new(), |ui| add(ui, bot.clone()));
        let plain = painted(calm("ada").size(32.0)).painted[0];
        let salted = painted(calm("ada").size(32.0).id_salt("ada")).painted[0];

        // Almost a third of its size on each side, for jumps.
        assert!((plain.width() - 52.0).abs() < 1.5, "{plain} in layout {layout}");
        assert_eq!(salted, plain, "in layout {layout}");
    }
}

#[test]
fn should_give_each_pixel_of_the_picture_one_of_the_screen() {
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 3.0] {
        let mut app = App::at_scale(scale);
        let frame = app.frame(Vec::new(), |ui| {
            ui.add_space(10.3);
            ui.add(Botijo::new("ada").size(33.0));
        });
        let [side, _] = frame.sent[0].1;
        let pixels = frame.painted[0] * scale;

        for edge in [pixels.left(), pixels.top(), pixels.right(), pixels.bottom()] {
            assert!((edge - edge.round()).abs() < 1e-3, "{edge} at {scale}");
        }

        assert_eq!(pixels.width().round() as usize, side);
    }
}

#[test]
fn should_keep_one_texture_and_change_it_in_place() {
    let mut app = App::default();
    let bot = Botijo::new("ada").state(State::Excited);

    assert!(!app.show(1, &bot).sent[0].0);

    for _ in 0..30 {
        assert!(app.show(1, &bot).sent.iter().all(|(is_in_place, ..)| *is_in_place));
        assert_eq!(app.textures(), 1);
    }
}

#[test]
fn should_let_go_of_the_texture_of_a_bot_that_is_gone() {
    let mut app = App::default();

    app.show(3, &Botijo::new("ada"));
    app.frame(Vec::new(), |_| {});
    app.frame(Vec::new(), |_| {});

    assert_eq!(app.textures(), 0);
}

#[test]
fn should_ask_for_frames_only_while_it_is_awake() {
    let mut app = App::default();

    assert!(!app.show(5, &Botijo::new("ada")).is_resting());
    assert!(App::default().show(5, &calm("ada")).is_resting());
    assert!(App::default().show(5, &Botijo::new("ada").animate(Animate::Never)).is_resting());
}

#[test]
fn should_play_a_gesture_and_rest_again() {
    let mut app = App::default();
    let still = app.show(5, &calm("ada"));
    let asked = app.frame(Vec::new(), |ui| ui.add(calm("ada")).play(Gesture::Hop));

    assert!(still.is_resting());
    assert_eq!(asked.sent.len(), 0);
    assert!(!asked.is_resting());
    assert_ne!(app.show(10, &calm("ada")).sent.len(), 0);
    assert!(app.show(600, &calm("ada")).is_resting());
}

#[test]
fn should_ignore_gestures_for_what_is_not_a_bot() {
    let mut app = App::default();

    app.frame(Vec::new(), |ui| ui.label("ada").play(Gesture::Hop));
    app.show(1, &calm("ada"));
    app.frame(Vec::new(), |ui| ui.label("ada").play(Gesture::Hop));
}

#[test]
fn should_come_out_of_nothing_only_once() {
    let mut app = App::default();
    let bot = calm("ada").enter(Gesture::Pop);
    let whole = area(App::default().show(1, &calm("ada")).picture());
    let born = area(app.show(1, &bot).picture());

    assert!(born * 2 < whole, "{born} of {whole}");
    assert!(app.show(600, &bot).is_resting());

    // It goes out of sight and comes back.
    app.frame(Vec::new(), |ui| {
        ui.set_clip_rect(Rect::NOTHING);
        ui.add(bot.clone());
    });

    assert_eq!(app.textures(), 0);
    assert_eq!(area(app.show(1, &bot).picture()), whole);
}

#[test]
fn should_find_its_own_way_to_something_else() {
    let mut app = App::default();
    let circle = calm("ada").shape(Shape::Circle);
    let star = calm("ada").shape(Shape::Star);
    let before = app.show(1, &circle).picture().to_vec();
    let after = App::default().show(1, &star).picture().to_vec();

    let halfway = app.show(6, &star).picture().to_vec();

    assert_ne!(halfway, before);
    assert_ne!(halfway, after);
    assert!(app.show(600, &star).is_resting());
}

#[test]
fn should_stretch_with_the_loudness_it_is_told() {
    let mut app = App::default();
    let mut height_at = |level: f32| {
        let bot = Botijo::new("ada").state(State::Speaking).level(level);
        let heard = (0..60).filter_map(|_| app.show(1, &bot).sent.pop());

        height(&heard.last().expect("a bot that moves").2)
    };
    let [quiet, loud, quiet_again] = [0.0, 1.0, 0.0].map(&mut height_at);

    assert!(loud > quiet && loud > quiet_again, "{quiet}, {loud}, {quiet_again}");
}

#[test]
fn should_tell_the_app_about_clicks() {
    let mut app = App::default();
    let bot = Botijo::new("ada").interactive(true).size(96.0);
    let mut center = Pos2::ZERO;
    let mut clicks = 0;
    let mut show = |app: &mut App, events| {
        app.frame(events, |ui| {
            let response = ui.add(bot.clone());

            center = response.rect.center();
            clicks += usize::from(response.clicked());
        });
        center
    };
    let center = show(&mut app, Vec::new());

    show(&mut app, vec![Event::PointerMoved(center)]);
    show(&mut app, vec![press(center, true)]);
    show(&mut app, vec![press(center, false)]);
    show(&mut app, Vec::new());

    assert_eq!(clicks, 1);
}

/// Shows a small app with the pointer somewhere, for long enough for egui to
/// have nothing else to do.
fn hovering(at: Pos2, mut ui: impl FnMut(&mut Ui) -> Response) -> Frame {
    let mut app = App::default();

    app.frame(Vec::new(), |root| _ = ui(root));
    app.frame(vec![Event::PointerMoved(at)], |root| _ = ui(root));
    (0..60).for_each(|_| _ = app.frame(Vec::new(), |root| _ = ui(root)));
    app.frame(Vec::new(), |root| _ = ui(root))
}

#[test]
fn should_perk_up_under_the_pointer_unless_something_covers_it() {
    let bot = || calm("ada").interactive(true).size(96.0);
    let at = pos2(40.0, 40.0);

    assert!(hovering(pos2(700.0, 500.0), |ui| ui.add(bot())).is_resting());
    assert!(!hovering(at, |ui| ui.add(bot())).is_resting());
    assert!(hovering(at, |ui| ui.add_enabled(false, bot())).is_resting());
    assert!(
        hovering(at, |ui| {
            let response = ui.add(bot());

            egui::Window::new("On top").fixed_pos(Pos2::ZERO).show(ui.ctx(), |ui| {
                ui.allocate_space(Vec2::splat(200.0));
            });
            response
        })
        .is_resting()
    );
}

#[test]
fn should_feel_a_press_even_if_the_click_is_for_something_else() {
    let mut app = App::default();
    let mut clicks = 0;
    let at = pos2(40.0, 40.0);
    let mut show = |events| {
        app.frame(events, |ui| {
            let card = ui.interact(WINDOW, ui.scope_id().with("card"), Sense::click());

            ui.add(calm("ada").interactive(true).sense(Sense::hover()).size(96.0));
            clicks += usize::from(card.clicked());
        })
    };

    show(Vec::new());
    show(vec![Event::PointerMoved(at)]);
    (0..120).for_each(|_| _ = show(Vec::new()));

    let perked = show(Vec::new());
    let pressed = show(vec![press(at, true)]);

    show(vec![press(at, false)]);
    show(Vec::new());

    assert!(perked.sent.len() <= 1);
    assert!(!pressed.is_resting());
    assert_eq!(clicks, 1);
}

#[test]
fn should_follow_the_pointer_and_look_where_it_is_told() {
    let pale = || Botijo::new("ada").color([250, 250, 250]).shape(Shape::Circle).size(96.0);
    let looking = |bot: Botijo, pointer: Option<Pos2>| {
        let mut app = App::default();

        app.frame(Vec::new(), |ui| _ = ui.add(bot.clone()));
        app.frame(pointer.map(Event::PointerMoved).into_iter().collect(), |ui| {
            ui.add(bot.clone());
        });
        (0..60).for_each(|_| _ = app.show(1, &bot));

        let mut frame = app.show(1, &bot);

        while frame.sent.is_empty() {
            frame = app.show(1, &bot);
        }

        eyes(frame.picture())
    };
    let right = looking(pale().follow(true), Some(pos2(700.0, 50.0)));
    let below = looking(pale().follow(true), Some(pos2(50.0, 590.0)));
    let told = looking(pale().look_at(pos2(50.0, 590.0)), Some(pos2(700.0, 50.0)));

    assert!(right.x > below.x + 5.0, "{right:?} {below:?}");
    assert!(below.y > right.y + 5.0, "{right:?} {below:?}");
    assert!((told - below).length() < 3.0, "{told:?} {below:?}");
}

#[test]
fn should_let_time_pass_once_in_a_frame_with_two_passes() {
    let bot = calm("ada").enter(Gesture::Hop);
    let draw = |ui: &mut Ui, passes: usize| {
        ui.add(bot.clone());

        if ui.ctx().current_pass_index() + 1 < passes {
            ui.ctx().request_discard("a test");
        }
    };
    let run = |passes: usize| {
        let mut app = App::default();

        for _ in 0..8 {
            app.frame(Vec::new(), |ui| draw(ui, passes));
        }

        app.show(1, &bot).picture().to_vec()
    };

    assert_eq!(run(1), run(2));
}

/// Shows a bot in the middle of a jump, with one frame that is drawn in some
/// other way. Returns what the bot looks like a bit later.
fn jumping(odd: impl Fn(&mut Ui, Botijo)) -> Vec<Color32> {
    let mut app = App::default();
    let bot = calm("ada").id_salt("ada").enter(Gesture::Hop);

    app.show(5, &bot);
    app.frame(Vec::new(), |ui| odd(ui, bot.clone()));
    app.show(3, &bot).picture().to_vec()
}

/// Makes egui draw the frame again. Returns whether this is the first time,
/// the only one that hears what happened.
fn start_over(ui: &Ui) -> bool {
    let is_first = ui.ctx().current_pass_index() == 0;

    if is_first {
        ui.ctx().request_discard("a test");
    }

    is_first
}

#[test]
fn should_go_on_with_its_life_when_a_frame_starts_over() {
    let smooth = jumping(|ui, bot| _ = ui.add(bot));
    let after_a_new_grid = jumping(|ui, bot| {
        egui::Grid::new("tab").show(ui, |ui| ui.label("Just opened"));
        ui.add(bot);
    });
    let after_an_early_return = jumping(|ui, bot| {
        if !start_over(ui) {
            ui.add(bot);
        }
    });

    assert!(after_a_new_grid == smooth, "a new grid should not change it");
    assert!(after_an_early_return == smooth, "a pass without it should not change it");
}

#[test]
fn should_feel_a_press_when_a_frame_starts_over() {
    let at = pos2(40.0, 40.0);
    let bot = calm("ada").interactive(true).size(96.0);
    let run = |starts_over: bool| {
        let mut app = App::default();

        app.show(1, &bot);
        app.frame(vec![Event::PointerMoved(at)], |ui| _ = ui.add(bot.clone()));
        app.show(30, &bot);
        app.frame(vec![press(at, true)], |ui| {
            _ = starts_over && start_over(ui);
            ui.add(bot.clone());
        });
        app.show(3, &bot).picture().to_vec()
    };

    assert!(run(true) == run(false), "it should give way as much");
}

#[test]
fn should_play_a_gesture_when_a_frame_starts_over() {
    let mut app = App::default();

    app.show(5, &calm("ada"));
    app.frame(Vec::new(), |ui| {
        let is_first = start_over(ui);
        let ada = ui.add(calm("ada"));

        if is_first {
            ada.play(Gesture::Hop);
        }
    });

    assert_ne!(app.show(10, &calm("ada")).sent.len(), 0);
}

#[test]
fn should_let_go_of_a_bot_out_of_sight_even_when_a_frame_starts_over() {
    let mut app = App::default();

    app.show(3, &calm("ada"));
    app.frame(Vec::new(), |ui| {
        start_over(ui);
        ui.set_clip_rect(Rect::NOTHING);
        ui.add(calm("ada"));
    });

    assert_eq!(app.textures(), 0);
}

#[test]
fn should_go_on_with_its_life_while_its_popup_is_measured_again() {
    let mut app = App::default();
    let still = App::default().show(1, &calm("ada")).picture().to_vec();
    let mut show = |is_measured: bool| {
        app.frame(Vec::new(), |ui| {
            let popup = egui::Area::new(Id::unique("popup")).sizing_pass(is_measured);

            popup.show(ui.ctx(), |ui| ui.add(calm("ada").enter(Gesture::Hop)));
        })
    };

    (0..5).for_each(|_| _ = show(false));
    assert_ne!(show(false).picture(), still);
    assert_eq!(show(true).painted.len(), 0);
    assert!(show(false).picture() != still, "it should be in the middle of its jump");
}

#[test]
fn should_keep_the_bots_of_another_window_until_it_is_closed() {
    let mut app = App::default();
    let other = ViewportId::from_hash_of("another window");
    let show = |app: &mut App, window: ViewportId, open: &[ViewportId]| {
        let mut input = app.input(Vec::new());

        input.viewport_id = window;
        input.viewports = open.iter().map(|id| (*id, ViewportInfo::default())).collect();
        app.ctx
            .run_ui(input, |ui| _ = ui.add(Botijo::new("ada").id_salt(window)))
            .drop_without_applying_deltas();
    };
    let both = [ViewportId::ROOT, other];

    show(&mut app, other, &both);

    for _ in 0..5 {
        show(&mut app, ViewportId::ROOT, &both);
        assert_eq!(app.textures(), 2);
    }

    show(&mut app, ViewportId::ROOT, &[ViewportId::ROOT]);
    assert_eq!(app.textures(), 1);
}

#[test]
fn should_keep_its_life_when_it_has_an_id_and_changes_place() {
    let mut app = App::default();
    let bot = calm("ada").id_salt("ada").enter(Gesture::Pop);

    app.show(600, &bot);

    let frame = app.frame(Vec::new(), |ui| {
        ui.label("Someone got in first");
        ui.add(bot.clone());
    });

    assert!(frame.is_resting());
    assert_eq!(frame.sent.len(), 0);
}

#[test]
fn should_survive_odd_sizes() {
    for size in [f32::NAN, f32::INFINITY, -4.0, 0.0, 0.2, 20_000.0] {
        App::default().show(2, &calm("ada").size(size));
    }
}
