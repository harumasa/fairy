//! Fairy's own drawing for the window, after the menus of Zenless Zone Zero:
//! cut-corner plates, hazard tape, round icon discs, slanted titles, and her
//! screen at the head of the sidebar. [`LOOK`] is off in Hex's tests.

use std::cell::Cell;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use rune::{
    Color, Curve, Easing, Edge, El, Icon, Image, LineCap, Live, LoopSpec, PointerHandled, Shape,
    Spring, SpringPair, TextStyle, Transition, Tx, WindowPointerEvent, WindowPointerKind, col, el,
    row, text,
};

pub(in crate::rune_ui) use crate::fairy::LOOK;

use super::super::Ui;
use super::Paint;
use crate::desktop::{host::ListenerStatus, i18n::tr};
use crate::feedback::Click;

const FLIP: Curve = Curve::tween(0.09, Easing::EASE_OUT);
/// How far big titles lean, in radians.
const LEAN: f32 = -0.17;

/// Which corners of a plate are cut off instead of rounded.
#[derive(Clone, Copy)]
struct Cuts {
    radius: f32,
    top_right: f32,
    bottom_right: f32,
}

/// A plate's outline `inset` from the element's edges, as SVG path data.
fn outline([w, h]: [f32; 2], cuts: Cuts, inset: f32) -> String {
    let (l, t, r, b) = (inset, inset, w - inset, h - inset);
    let radius = (cuts.radius - inset).max(0.0).min((b - t) / 2.0);
    // Parallel cuts keep their distance when each moves in by this much.
    let cut = |size: f32| (size - inset * 0.586).max(0.0).min((b - t) / 2.0);
    let corner = |size: f32, from: (f32, f32), to: (f32, f32)| {
        let (fx, fy) = from;
        let (tx, ty) = to;
        if size > 0.0 {
            format!("L{fx} {fy} L{tx} {ty} ")
        } else {
            format!("L{fx} {fy} A{radius} {radius} 0 0 1 {tx} {ty} ")
        }
    };
    let reach = |size: f32| if size > 0.0 { cut(size) } else { radius };
    let (tr, br) = (reach(cuts.top_right), reach(cuts.bottom_right));
    format!(
        "M{} {t} {}{}L{} {b} A{radius} {radius} 0 0 1 {l} {} L{l} {} A{radius} {radius} 0 0 1 {} {t} Z",
        l + radius,
        corner(cuts.top_right, (r - tr, t), (r, t + tr)),
        corner(cuts.bottom_right, (r, b - br), (r - br, b)),
        l + radius,
        b - radius,
        t + radius,
        l + radius,
    )
}

/// The window's content panel: a dark sheet in a double outline, its top
/// right corner cut like the game's menus.
pub(super) fn panel(p: Paint, panel: El) -> El {
    let c = &p.k.c;
    let (fill, outer, inner) = (c.bg_base, c.border_strong, c.border_base);
    let cuts = Cuts {
        radius: 18.0,
        top_right: 30.0,
        bottom_right: 0.0,
    };
    panel
        .fill(Color::TRANSPARENT)
        .shape_with(move |size, _| {
            Shape::new()
                .fill_svg(&outline(size, cuts, 0.0), fill)
                .stroke_svg(&outline(size, cuts, 0.75), 1.5, LineCap::Butt, outer)
                .stroke_svg(&outline(size, cuts, 3.5), 1.0, LineCap::Butt, inner)
        })
        // Pages scroll inside both lines.
        .radius(14.0)
        .padding(4.0)
}

/// A group of settings: a plate with one cut corner.
pub(in crate::rune_ui) fn plate(p: Paint, key: &str) -> El {
    let fill = p.k.c.layer_01;
    let edge = p.k.c.border_base;
    let cuts = Cuts {
        radius: 12.0,
        top_right: 0.0,
        bottom_right: 16.0,
    };
    col().key(key).shape_with(move |size, _| {
        Shape::new()
            .fill_svg(&outline(size, cuts, 0.0), fill)
            .stroke_svg(&outline(size, cuts, 0.5), 1.0, LineCap::Butt, edge)
    })
}

/// Hazard tape, `width` long.
pub(in crate::rune_ui) fn tape(p: Paint, width: f32) -> El {
    const HEIGHT: f32 = 6.0;
    const STEP: f32 = 12.0;
    let (ground, bright) = (p.k.c.text_contrast, p.k.c.bg_contrast);
    el().key("tape")
        .size(width, HEIGHT)
        .clip_soft(0.0)
        .shape_with(move |[w, h], _| {
            let base = [[h, 0.0], [w, 0.0], [w, h], [0.0, h]];
            let mut tape = Shape::new().fill(base, ground);
            let mut x = 0.0;
            while x < w {
                let stripe = [
                    [x + h, 0.0],
                    [x + h + STEP / 2.0, 0.0],
                    [x + STEP / 2.0, h],
                    [x, h],
                ];
                tape = tape.fill(stripe, bright);
                x += STEP;
            }
            tape
        })
        .a11y_hidden()
}

/// The line under a page's title, ending in tape.
pub(in crate::rune_ui) fn header_rule(p: Paint, key: &str, page: &str) -> El {
    row()
        .key(key)
        .center_y()
        .child(el().h(2.0).grow(1.0).fill(p.k.c.border_base))
        .child(
            el().key("tape-slot")
                .size(108.0, 6.0)
                .clip_soft(0.0)
                .child(arrive(
                    tape(p, 108.0),
                    page,
                    Transition::move_edge(Edge::Trailing),
                )),
        )
        .a11y_hidden()
}

/// A page's title.
pub(in crate::rune_ui) fn title(words: El, page: &str) -> El {
    let from = Transition::offset(-22.0, 0.0).combined(Transition::opacity());
    arrive(lean(words), page, from)
}

/// A page's name in the sidebar.
pub(in crate::rune_ui) const NAV: TextStyle = TextStyle::new(14.0, 640.0).lh(18.0);
/// A page's title.
pub(in crate::rune_ui) const TITLE: TextStyle = TextStyle::new(27.0, 800.0).lh(32.0);

pub(in crate::rune_ui) fn lean(words: El) -> El {
    words.skew_xy(LEAN, 0.0).origin(0.0, 1.0)
}

/// A round disc behind a glyph, as the game puts behind every menu icon.
pub(in crate::rune_ui) fn disc(p: Paint, glyph: &'static Icon, size: f32, lit: bool) -> El {
    let c = &p.k.c;
    let (fill, ring, ink) = if lit {
        (c.bg_accent, c.bg_accent, c.white)
    } else {
        (c.bg_deep, c.border_strong, c.icon_base)
    };
    row()
        .key("icon")
        .size(size, size)
        .center()
        .radius(size / 2.0)
        .fill(if p.k.dark || lit { fill } else { c.layer_02 })
        .border(1.0, ring)
        .child(rune::icon(glyph, (size * 0.58).round()).color(ink))
        .a11y_hidden()
}

/// A settings row's glyph on its disc, which reaches past the glyph's own box
/// so the row keeps its measure.
pub(in crate::rune_ui) fn row_disc(p: Paint, glyph: &'static Icon) -> El {
    const DISC: f32 = 26.0;
    let past = (DISC - super::METRICS.icon) / 2.0;
    disc(p, glyph, DISC, false)
        .ml(-past)
        .mr(-past)
        .mt(-past)
        .mb(-past)
}

/// A sheet over the window: the content panel again, smaller.
pub(in crate::rune_ui) fn sheet(p: Paint, sheet: El) -> El {
    let c = &p.k.c;
    let (fill, outer, inner) = (c.bg_base, c.border_strong, c.border_base);
    let cuts = Cuts {
        radius: 18.0,
        top_right: 24.0,
        bottom_right: 0.0,
    };
    sheet.radius(18.0).shape_with(move |size, _| {
        Shape::new()
            .fill_svg(&outline(size, cuts, 0.0), fill)
            .stroke_svg(&outline(size, cuts, 0.75), 1.5, LineCap::Butt, outer)
            .stroke_svg(&outline(size, cuts, 3.5), 1.0, LineCap::Butt, inner)
    })
}

/// Printed dots that thin out toward the left, behind a page's title.
pub(in crate::rune_ui) fn halftone(p: Paint) -> El {
    const STEP: f32 = 7.0;
    let ink = if p.k.dark {
        p.k.c.layer_02
    } else {
        p.k.c.layer_03
    };
    el().key("halftone")
        .pin(None, Some(0.0), Some(0.0), Some(0.0))
        .w(300.0)
        .shape_with(move |[w, h], _| {
            let mut dots = Shape::new();
            let mut line = 0;
            let mut y = STEP;
            while y < h - 2.0 {
                let mut x = if line % 2 == 0 { 0.0 } else { STEP / 2.0 };
                // The panel's corner is cut off here.
                while x < w - (34.0 - y).max(4.0) {
                    let r = 2.4 * x / w;
                    dots = dots.rounded_rect([x - r, y - r, 2.0 * r, 2.0 * r], r, ink);
                    x += STEP;
                }
                y += STEP / 2.0 * 1.732;
                line += 1;
            }
            dots
        })
        .a11y_hidden()
}

/// Under the pointer a button turns into the bright plate the chosen tab is,
/// and takes the tape's color while pressed. The main action starts in it.
pub(super) fn push(
    button: rune_kit::Button,
    kit: &rune_kit::Kit,
    build: impl FnOnce(rune_kit::Button) -> El,
) -> El {
    if !LOOK {
        return build(button);
    }
    let c = kit.c;
    let button = build(button.skin_with(move |mut skin| {
        skin.sheen = None;
        if skin.fill == c.bg_contrast {
            skin.hover = c.text_base;
        } else {
            skin.hover = skin.ink;
        }
        skin.pressed = c.bg_contrast;
        skin
    }));
    if button.cold.a11y.disabled {
        return button;
    }
    let mut button = button
        .hover_group_pointer()
        .press_scale(0.95)
        .hover_motion(FLIP, FLIP);
    // Its words and glyph turn with the plate.
    for part in std::mem::take(&mut button.children) {
        button = button.child(part.group_color(c.bg_deep).group_motion(FLIP, FLIP));
    }
    button
}

/// Leans a small control the way the titles lean.
fn tilt(control: El) -> El {
    control.skew_xy(LEAN, 0.0)
}

/// Hex's small squared switch, leaning and a little larger.
pub(in crate::rune_ui) fn switch(switch: El) -> El {
    if !LOOK {
        return switch;
    }
    tilt(switch).scale(1.18).origin(1.0, 0.5)
}

/// A checkbox to match the switch.
pub(in crate::rune_ui) fn check(p: Paint, size: f32, on: bool) -> El {
    let c = &p.k.c;
    let mark = rune::icon(p.k.glyph.check_small, size)
        .key("mark")
        .color(c.white)
        .opacity(if on { 1.0 } else { 0.0 });
    let (fill, edge) = if on {
        (c.bg_accent, c.bg_accent)
    } else {
        (c.bg_deep, c.border_strong)
    };
    tilt(el().size(size, size))
        .key("box")
        .center()
        .radius(4.0)
        .fill(fill)
        .border(1.5, edge)
        .child(mark)
        .a11y_hidden()
}

/// Lands a page change at once, all but what `arrive` brings in.
pub(in crate::rune_ui) fn turn_page(tx: &mut Tx) {
    if LOOK {
        tx.instant();
    } else {
        tx.settle();
    }
}

/// The page's title slides in along its lean, and the tape runs out under it.
/// Both play once, when a page opens.
fn arrive(part: El, page: &str, from: Transition) -> El {
    part.key(format!("{page}-arrives"))
        .transition(
            Transition::asymmetric(from, Transition::none()).springs(SpringPair::new(
                Spring::new(0.34, 0.12),
                Spring::new(0.1, 0.0),
            )),
        )
        .enter_in_instant()
}

/// The window's corners and switches; overlays keep Hex's.
pub(super) fn shape(kit: &mut rune_kit::Kit) {
    kit.radius = rune_kit::Radius {
        xs: 4.0,
        sm: 8.0,
        md: 11.0,
        lg: 14.0,
        xl: 18.0,
    };
    let c = kit.c;
    kit.metrics.switch_look = Some(rune_kit::SwitchLook {
        track_border: 1.0,
        track_border_off: c.border_strong,
        ..rune_kit::SwitchLook::flat(kit)
    });
    // The chosen segment is the bright plate, as a chosen tab is in the game.
    kit.metrics.segmented = Some(rune_kit::SegmentedMetrics {
        height: 28.0,
        radius: 14.0,
        inset: 3.0,
        gap: 2.0,
        ..rune_kit::SegmentedMetrics::kit(kit)
    });
    kit.metrics.segmented_look = Some(rune_kit::SegmentedLook {
        track_fill: if kit.dark { c.bg_deep } else { c.layer_03 },
        track_border_width: 1.0,
        track_border_color: c.border_base,
        indicator_fill: c.text_base,
        indicator_border_width: 0.0,
        active_ink: c.bg_deep,
        ..rune_kit::SegmentedLook::kit(kit)
    });
}

/// One picture from the game, decoded once.
pub(in crate::rune_ui) fn picture(
    slot: &'static OnceLock<Option<Image>>,
    bytes: &'static [u8],
) -> Option<&'static Image> {
    slot.get_or_init(|| {
        let cache = rune::ImageCache::new(std::sync::Arc::new(|| {}));
        let image = cache.load(bytes);
        image.wait().ok()?;
        // The image reports ready a moment before its pixels hold it.
        while image.pixels().size() == (0, 0) {
            std::thread::yield_now();
        }
        Some(image)
    })
    .as_ref()
}

/// The game's own mark for Fairy raising an alarm.
pub(in crate::rune_ui) fn alarm(size: f32) -> El {
    static ALARM: OnceLock<Option<Image>> = OnceLock::new();
    let bytes = include_bytes!("../../../assets/fairy/warning.png");
    layer(&ALARM, bytes, "alarm", size).a11y_hidden()
}

fn layer(slot: &'static OnceLock<Option<Image>>, bytes: &'static [u8], key: &str, size: f32) -> El {
    let layer = el().key(key).size(size, size);
    match picture(slot, bytes) {
        Some(image) => layer.pixels(image.pixels()),
        None => layer,
    }
}

/// One of the four Keys on her screen: the name, the eye, its iris, and the
/// screen behind with the color under it. `assets/fairy/keys.py` made them.
struct Face {
    name: &'static str,
    pictures: [&'static [u8]; 3],
    ground: u32,
}

const FACES: [Face; 4] = [
    Face {
        name: "Fairy",
        pictures: [
            include_bytes!("../../../assets/fairy/eye.png"),
            include_bytes!("../../../assets/fairy/iris.png"),
            include_bytes!("../../../assets/fairy/screen.png"),
        ],
        ground: 0x173f8c,
    },
    Face {
        name: "Jinni",
        pictures: [
            include_bytes!("../../../assets/fairy/jinni-eye.png"),
            include_bytes!("../../../assets/fairy/jinni-iris.png"),
            include_bytes!("../../../assets/fairy/jinni-screen.png"),
        ],
        ground: 0x3a3b40,
    },
    Face {
        name: "Youkai",
        pictures: [
            include_bytes!("../../../assets/fairy/youkai-eye.png"),
            include_bytes!("../../../assets/fairy/youkai-iris.png"),
            include_bytes!("../../../assets/fairy/youkai-screen.png"),
        ],
        ground: 0x5b213c,
    },
    Face {
        name: "Ghost",
        pictures: [
            include_bytes!("../../../assets/fairy/ghost-eye.png"),
            include_bytes!("../../../assets/fairy/ghost-iris.png"),
            include_bytes!("../../../assets/fairy/ghost-screen.png"),
        ],
        ground: 0x4a0a26,
    },
];

/// The worn Key, with where its pictures are kept.
fn face() -> (&'static Face, &'static [OnceLock<Option<Image>>; 3]) {
    static KEPT: [[OnceLock<Option<Image>>; 3]; 4] = [const { [const { OnceLock::new() }; 3] }; 4];
    let key = crate::fairy::key();
    (&FACES[key], &KEPT[key])
}

/// Fairy's eye, turned toward `look`: right is `[1.0, 0.0]`, down `[0.0, 1.0]`.
pub(in crate::rune_ui) fn eye(size: f32, look: [f32; 2]) -> El {
    let (face, kept) = face();
    // How the two were cut from the original.
    let iris = size * 0.514;
    let reach = size * 0.074;
    let rest = (size - iris) / 2.0;
    let looking = LOOKING.with(Live::clone);
    let (at, _) = EYE.get();
    EYE.set((at, reach));
    if !follow() {
        looking.set(look.map(|part| part * reach));
    }
    let squint = SQUINT.with(Live::clone);
    layer(&kept[0], face.pictures[0], "eye", size)
        .child(
            layer(&kept[1], face.pictures[1], "iris", iris)
                .absolute(rest, rest)
                .live_offset(looking.smooth(Spring::new(0.32, 0.18)))
                .live_scale(squint.smooth(Spring::new(0.22, 0.45))),
        )
        .on_layout_any(|[x, y, w, h], tx| {
            let (_, reach) = EYE.get();
            EYE.set(([x + w / 2.0, y + h / 2.0], reach));
            tx.live_only();
        })
}

// Her eye, driven past the view: following the pointer rebuilds nothing.
thread_local! {
    /// Where her iris is, in points from the middle.
    static LOOKING: Live<[f32; 2]> = Live::new([0.0, 0.0]);
    static SQUINT: Live<f32> = Live::new(1.0);
    /// Her eye's middle in the window, and how far its iris travels.
    static EYE: Cell<([f32; 2], f32)> = const { Cell::new(([0.0; 2], 0.0)) };
    /// The pointer, once it has been over the window; never under Reduce
    /// Motion.
    static POINTER: Cell<Option<[f32; 2]>> = const { Cell::new(None) };
    static STILL: Cell<bool> = const { Cell::new(false) };
    /// Whether her window has the keyboard.
    static FRONT: Cell<bool> = const { Cell::new(true) };
    /// When something last sounded for itself.
    static SOUNDED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Sets how often her window draws, and what moves her eye.
pub(in crate::rune_ui) fn drive(app: rune::App<Ui>) -> rune::App<Ui> {
    app.ambient_fps(60.0)
        .unfocused_fps(15.0)
        .on_focus(front)
        .on_window_pointer(watch)
}

/// Rests her eye while another app is in front: a pointer crossing the window
/// then draws nothing.
fn front(_: &mut Ui, front: bool, tx: &mut Tx) {
    FRONT.set(front);
    SQUINT.with(|squint| squint.set(1.0));
    tx.live_only();
}

/// Keeps her eye from following the pointer while `still`.
pub(in crate::rune_ui) fn hold_still(still: bool) {
    STILL.set(still);
    if still {
        POINTER.set(None);
    }
}

/// Which way she looks at a pointer `at` from an eye at `eye`: all the way
/// from 130 pt out, and straight at it closer in.
fn toward(eye: [f32; 2], at: [f32; 2]) -> [f32; 2] {
    let (x, y) = (at[0] - eye[0], at[1] - eye[1]);
    let far = x.hypot(y).max(130.0);
    [x / far, y / far]
}

/// Turns her eye to the pointer, if it has been here.
fn follow() -> bool {
    let Some(at) = POINTER.get() else {
        return false;
    };
    let (eye, reach) = EYE.get();
    let look = toward(eye, at).map(|part| part * reach);
    LOOKING.with(|looking| looking.set(look));
    true
}

/// Everything the pointer does in the window: her eye follows it and
/// narrows at a press, and what it presses clicks.
fn watch(event: &WindowPointerEvent) {
    if !LOOK {
        return;
    }
    if !STILL.get() && FRONT.get() {
        POINTER.set(Some(event.pos()));
        follow();
    }
    match event.kind() {
        WindowPointerKind::Down => {
            if !STILL.get() {
                SQUINT.with(|squint| squint.set(0.86));
            }
            let own = SOUNDED
                .take()
                .is_some_and(|at| at.elapsed() < Duration::from_millis(60));
            let quiet = matches!(event.role(), "" | "group" | "none" | "slider" | "main");
            if !own && !quiet && !event.disabled() && event.handled() == PointerHandled::Handler {
                crate::feedback::click(Click::Press);
            }
        }
        WindowPointerKind::Up => {
            SQUINT.with(|squint| squint.set(1.0));
        }
        _ => {}
    }
}

/// Plays the sound of what was pressed, in place of a plain click.
pub(in crate::rune_ui) fn sound(click: Click) {
    if LOOK {
        SOUNDED.set(Some(Instant::now()));
        crate::feedback::click(click);
    }
}

#[cfg(test)]
mod tests {
    use super::toward;

    #[test]
    fn her_eye_turns_to_the_pointer_and_never_past_its_reach() {
        let eye = [60.0, 90.0];
        assert_eq!(toward(eye, eye), [0.0, 0.0]);
        assert_eq!(toward(eye, [860.0, 90.0]), [1.0, 0.0]);
        let [x, y] = toward(eye, [86.0, 90.0]);
        assert!((x - 0.2).abs() < 1e-6 && y == 0.0);
        let [x, y] = toward(eye, [700.0, 600.0]);
        assert!((x.hypot(y) - 1.0).abs() < 1e-6);
    }
}

/// Fairy on her monitor, with what she is doing. Her eye looks toward the
/// open page, `gaze` of the way down the sidebar.
pub(in crate::rune_ui) fn screen(p: Paint, status: Option<ListenerStatus>, gaze: f32) -> El {
    let (face, kept) = face();
    let status = status.unwrap_or_default();
    let trouble = matches!(
        status,
        ListenerStatus::CouldNotEnable
            | ListenerStatus::ModelRequired
            | ListenerStatus::WaitingForSetup
            | ListenerStatus::Stopped
    );
    let (sin, cos) = (0.25 + gaze.clamp(0.0, 1.0) * 1.35).sin_cos();
    let mut eye = eye(68.0, [cos, sin]);
    if matches!(
        status,
        ListenerStatus::Recording | ListenerStatus::Transcribing
    ) {
        eye = eye.looping(LoopSpec::scale(1.2, 0.0, 1.0, 1.07));
    }
    let words = tr(status.name());
    let mut screen = row()
        .key("fairy-screen")
        .role("status")
        .label(format!("{}, {words}", face.name))
        .h(84.0)
        .px(8.0)
        .gap(10.0)
        .center_y()
        .radius(14.0)
        .clip_rounded(14.0)
        .border(2.0, p.k.c.border_strong)
        .fill(Color::srgb(face.ground));
    if let Some(image) = picture(&kept[2], face.pictures[2]) {
        screen = screen.pixels(image.pixels());
    }
    screen.child(eye).child(
        col()
            .key("says")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .gap(2.0)
            .child(lean(
                text(face.name)
                    .font(TextStyle::new(20.0, 800.0).lh(24.0))
                    .color(Color::srgb(0xffffff)),
            ))
            .child(
                text(words)
                    .key("status")
                    .font(TextStyle::new(12.0, 600.0).lh(15.0))
                    .color(Color::srgb(if trouble { 0xfccc00 } else { 0xdfe9ff }))
                    .wrap(),
            )
            .a11y_hidden(),
    )
}
