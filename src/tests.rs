use crate::model::icon_gap::IconPair;
use crate::{
    editor::{Editor, physical},
    look,
    model::{Format, Layout, Screen, Zone, decode, templates},
    storage::{self, Display},
};
use eframe::egui::{self, Context, Event, Modifiers, PointerButton, RawInput, pos2};
use serde_json::json;

const S: Screen = Screen { w: 6144., h: 1728. };

// These tests inspect UI state and shapes without a renderer or GPU textures.
fn without_textures(mut output: egui::FullOutput) -> egui::FullOutput {
    output.textures_delta.clear();
    output
}

#[test]
fn super_ultrawide_preview_is_not_stretched() {
    let r = look::fit(look::at(0., 0., 625., 260.), S);
    assert_eq!(r.width(), 625.);
    assert_eq!(r.height(), 175.78125);
    let r = look::fit(look::at(0., 0., 7680., 2160.), S);
    assert_eq!(r.size(), egui::vec2(7680., 2160.));
}

#[test]
fn gap_is_part_of_the_frame_calculation() {
    let screen = Screen { w: 2000., h: 1200. };
    let z = Zone::new(0., 0., 25., 100.);
    assert_eq!(z.frame(screen, 8.), [8., 8., 490., 1184.]);
    let frame = Zone::new(25., 0., 50., 100.).frame(screen, 8.);
    assert_eq!(frame, [506., 8., 988., 1184.]);
    assert_eq!(physical(frame, 1.25), [633., 10., 1235., 1480.]);
}

#[test]
fn exact_logical_pixel_roundtrip() {
    for gap in [0., 6., 10., 32.] {
        let mut z = Zone::new(0., 0., 100., 100.);
        for (i, v) in [(2, 1536.), (3, 864.), (0, 137.), (1, 111.)] {
            z.set_pixel(i, v, S, gap);
        }
        assert_eq!(z.frame(S, gap), [137., 111., 1536., 864.]);
        assert_eq!(&physical(z.frame(S, gap), 1.25)[2..], &[1920., 1080.]);
        z.drag(0, 0, 100. / (S.w - gap), 0.01);
        assert_eq!(z.frame(S, gap)[0], 138.);
        z.drag(0, 0, 500., 0.01);
        assert_eq!(z.end(0), 100.);
    }
}

#[test]
fn every_template_fits() {
    for n in 2..=12 {
        let t = templates(n);
        assert_eq!(t.len(), 6);
        for (i, l) in t.iter().enumerate() {
            assert_eq!(l.zones.len(), if i == 0 { 1 } else { n });
            assert!(l.fits(S));
            assert_eq!(l.is_grid(), i != 1);
        }
    }
}

#[test]
fn split_move_and_merge_t_junction() {
    let mut l = templates(2).remove(2);
    assert!(l.split(0, 1, 55., 1.));
    let bar = l.dividers().into_iter().find(|d| d.axis == 0).unwrap();
    assert_eq!(bar.sides.len(), 3);
    l.slide(&bar, 33., 1.);
    assert_eq!(l.zones[1].width, 33.);
    assert_eq!(l.zones[2].x, 33.);
    assert!(l.is_grid());
    let selected = l.selection(Zone::new(5., 40., 1., 30.));
    assert_eq!(selected, vec![0, 1]);
    l.merge(&selected);
    assert_eq!(l.zones[0], Zone::new(0., 0., 33., 100.));
    assert!(l.is_grid());
}

#[test]
fn corner_contacts_are_independent() {
    let mut l = templates(4).remove(4);
    let bars = l.dividers();
    assert_eq!(bars.len(), 4);
    l.slide(&bars[0], 120., 0.5);
    assert!(l.is_grid());
    assert_eq!(l.zones[1].width, 50.);
}

#[test]
fn custom_grid_preserves_thin_cells_and_child_order() {
    let b = json!({"custom-layouts":[{"name":"Example","type":"grid","info":{
        "rows":2,"columns":3,"columns-percentage":[5000,184,4816],"rows-percentage":[6500,3500],
        "cell-child-map":[[1,2,0],[1,2,3]],"spacing":6,"show-spacing":true
    }}]});
    let layout = decode(b.to_string().as_bytes(), true).unwrap().remove(0);
    assert_eq!(layout.zones.len(), 4);
    assert!((layout.zones[2].width - 1.84).abs() < 0.000001);
    assert_eq!(layout.zones[2].height, 100.);
    assert_eq!(layout.zones[0].height, 65.);
    assert_eq!(layout.gap(), 6.);
    assert!(layout.is_grid());
    assert!(decode(b.to_string().as_bytes(), false).is_err());
}

#[test]
fn custom_canvas_keeps_overlaps() {
    let b = json!({"custom-layouts":[{"name":"Demo","type":"canvas","info":{
        "ref-width":1000,"ref-height":500,"zones":[{"X":100,"Y":75,"width":200,"height":250},{"X":120,"Y":80,"width":200,"height":250}]
    }}]});
    let layout = decode(b.to_string().as_bytes(), true).unwrap().remove(0);
    assert_eq!(layout.zones[0], Zone::new(10., 15., 20., 50.));
    assert!(!layout.is_grid());
}

#[test]
fn invalid_file_is_never_partially_imported() {
    let mut bad = templates(3);
    bad[1].zones[1].x = -1.;
    assert!(decode(&serde_json::to_vec(&bad).unwrap(), true).is_err());
    assert!(decode(b"[]", true).is_err());
    let malformed = json!({"custom-layouts":[{"name":"Demo","type":"grid","info":{
        "rows":2,"columns":2,"rows-percentage":[50,50],"columns-percentage":[50,50],
        "cell-child-map":[[0,0],[0,1]],"show-spacing":true,"spacing":10
    }}]});
    assert!(decode(malformed.to_string().as_bytes(), true).is_err());
    assert!(!Layout::new("x", 100, vec![Zone::new(0., 0., 1., 1.)]).fits(S));
}

#[test]
fn selected_export_omits_private_properties_by_default() {
    let file = json!([{"name":"My layout","padding":0,"notes":"local","zones":[
        {"x":0,"y":0,"width":100,"height":100,"applications":["test.app"],"edgeSnap":true}
    ]}]);
    let l = decode(file.to_string().as_bytes(), false)
        .unwrap()
        .remove(0);
    for f in [Format::KZones, Format::Magnetile, Format::PlasmaZones] {
        let clean = l.for_export(f, true);
        assert_eq!(
            clean,
            Layout::new("My layout", 0, vec![Zone::new(0., 0., 100., 100.)])
        );
    }
    assert_eq!(l.for_export(Format::Magnetile, false), l);
    let full = serde_json::to_value(l.for_export(Format::PlasmaZones, false)).unwrap();
    assert_eq!(full["zones"][0]["applications"][0], "test.app");
    assert!(full["zones"][0].get("edgeSnap").is_none());
}

#[test]
fn exported_files_open_without_precision_loss() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("test.json");
    let layouts = templates(7);
    storage::export(&file, &layouts).unwrap();
    assert_eq!(storage::import(&file).unwrap(), layouts);
}

#[test]
fn the_grain_is_stable_and_varies_in_both_directions() {
    let a = look::brushing();
    let b = look::brushing();
    assert_eq!(a.pixels, b.pixels);
    assert_ne!(&a.pixels[..256], &a.pixels[256..512]);
    assert_ne!(&a.pixels[..1024], &a.pixels[1024..2048]);
}

struct Harness {
    ctx: Context,
    editor: Editor,
    theme: look::Theme,
}
impl Harness {
    fn new(grid: bool) -> Self {
        let ctx = Context::default();
        look::fonts(&ctx);
        let theme = look::Theme::read(&ctx);
        theme.setup(&ctx);
        let mut h = Self {
            ctx,
            theme,
            editor: Editor::new(templates(3).remove(2), grid, None),
        };
        h.step(vec![], Modifiers::NONE);
        h.step(vec![], Modifiers::NONE);
        h
    }
    fn step(&mut self, events: Vec<Event>, modifiers: Modifiers) -> egui::FullOutput {
        let input = RawInput {
            screen_rect: Some(look::at(0., 0., 1920., 1080.)),
            events: std::iter::once(Event::ModifiersChanged(modifiers))
                .chain(events)
                .collect(),
            ..Default::default()
        };
        let display = Display {
            name: "test".into(),
            screen: Screen { w: 1920., h: 1080. },
            resolution: Screen { w: 1920., h: 1080. },
            dpi: None,
            scale: 1.,
        };
        without_textures(self.ctx.run_ui(input, |ui| {
            self.editor.show(ui, &display, self.theme, false);
        }))
    }
    fn gesture(&mut self, start: [f32; 2], end: [f32; 2], mods: Modifiers) {
        self.pointer(start, end, mods, PointerButton::Primary);
    }
    fn pointer(&mut self, start: [f32; 2], end: [f32; 2], mods: Modifiers, button: PointerButton) {
        let (p, q) = (start.into(), end.into());
        let button = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button,
            modifiers: mods,
        };
        self.step(vec![Event::PointerMoved(p)], mods);
        self.step(vec![button(p, true)], mods);
        self.step(vec![Event::PointerMoved(q)], mods);
        self.step(vec![button(q, false)], mods);
    }
}

#[test]
fn desktop_shows_through_fullscreen_zones_only() {
    let sample = |frame: egui::FullOutput| {
        frame.shapes.iter().fold(1_f32, |light, shape| {
            if let egui::Shape::Rect(rect) = &shape.shape
                && rect.rect.contains(pos2(300., 600.))
            {
                light * (1. - f32::from(rect.fill.a()) / 255.)
            } else {
                light
            }
        })
    };
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        for grid in [true, false] {
            let mut h = Harness::new(grid);
            h.theme = look::Theme::from_palette("", Some(theme));
            h.theme.setup(&h.ctx);
            let layout = h.editor.layout.clone();
            for full in [true, false, true] {
                h.editor.full = full;
                let visible = sample(h.step(vec![], Modifiers::NONE));
                let expected = if full { 0.5 } else { 0. };
                assert!((visible - expected).abs() < 0.01);
                assert_eq!(h.editor.layout, layout);
            }
        }
    }
}

#[test]
fn right_click_undo_is_canvas_only_and_preserves_redo() {
    for full in [true, false] {
        for grid in [true, false] {
            let mut h = Harness::new(grid);
            h.editor.full = full;
            h.step(vec![], Modifiers::NONE);
            h.step(vec![], Modifiers::NONE);
            let original = h.editor.layout.clone();
            let p = [300., 600.];
            h.gesture(p, if grid { p } else { [358., 602.] }, Modifiers::NONE);
            let edited = h.editor.layout.clone();
            assert_ne!(original, edited);
            let right =
                |h: &mut Harness, p| h.pointer(p, p, Modifiers::NONE, PointerButton::Secondary);
            right(&mut h, [790., 90.]);
            assert_eq!(h.editor.layout, edited);
            right(&mut h, p);
            assert_eq!(h.editor.layout, original);
            right(&mut h, p);
            assert_eq!(h.editor.layout, original);
            let redo = Modifiers::COMMAND | Modifiers::SHIFT;
            h.step(
                vec![Event::Key {
                    key: egui::Key::Z,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: redo,
                }],
                redo,
            );
            assert_eq!(h.editor.layout, edited);
        }
    }
}

#[test]
fn undo_and_redo_accept_modifiers_released_in_the_same_frame() {
    let mut h = Harness::new(true);
    let before = h.editor.layout.clone();
    h.gesture([300., 600.], [300., 600.], Modifiers::NONE);
    let after = h.editor.layout.clone();
    assert_ne!(before, after);
    for (modifiers, expected) in [
        (Modifiers::COMMAND, &before),
        (Modifiers::COMMAND | Modifiers::SHIFT, &after),
    ] {
        let key = |pressed| Event::Key {
            key: egui::Key::Z,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        h.step(
            vec![
                key(true),
                key(false),
                Event::ModifiersChanged(Modifiers::NONE),
            ],
            modifiers,
        );
        assert_eq!(&h.editor.layout, expected);
    }
}

#[test]
fn pointer_splits_in_both_directions_and_drags_divider() {
    let mut h = Harness::new(true);
    h.gesture([300., 600.], [300., 600.], Modifiers::NONE);
    assert_eq!(h.editor.layout.zones.len(), 4);
    h.gesture([220., 650.], [220., 650.], Modifiers::SHIFT);
    assert_eq!(h.editor.layout.zones.len(), 5);
    let before = h.editor.layout.zones[0].width;
    h.gesture([300., 540.], [395., 540.], Modifiers::NONE);
    assert!(h.editor.layout.zones[0].width > before);
    assert!(h.editor.layout.is_grid());
}

#[test]
fn free_placeholder_drag_and_keyboard_precision() {
    let mut h = Harness::new(false);
    h.gesture([250., 500.], [350., 500.], Modifiers::NONE);
    let s = Screen { w: 1920., h: 1080. };
    assert_eq!(h.editor.layout.zones[0].frame(s, 16.)[0], 116.);
    h.step(
        vec![
            Event::PointerMoved(pos2(350., 500.)),
            Event::Key {
                key: egui::Key::ArrowRight,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
        Modifiers::CTRL,
    );
    assert_eq!(h.editor.layout.zones[0].frame(s, 16.)[0], 117.);
}

#[test]
fn compact_designs_tile_every_format_including_portrait() {
    use crate::designs::{FORMATS, PER_GROUP, compact, nearest};
    let cases = [
        (2540., 1440., 0),
        (2560., 1440., 0),
        (3840., 2160., 0),
        (2560., 1600., 1),
        (3840., 2400., 1),
        (3440., 1440., 2),
        (3840., 1600., 2),
        (5120., 1440., 3),
        (7680., 2160., 3),
    ];
    for portrait in [false, true] {
        for (w, h, group) in cases {
            for scale in [1.0_f64, 1.25, 1.5, 2.] {
                let (w, h) = if portrait { (h, w) } else { (w, h) };
                let screen = Screen {
                    w: (w / scale).round(),
                    h: (h / scale).round(),
                };
                assert_eq!(nearest(screen), group);
                let items = compact(screen);
                assert_eq!(items.len(), FORMATS.len() * PER_GROUP);
                assert_eq!(items.len(), 16);
                for (i, plan) in items.iter().enumerate() {
                    assert!(plan.is_grid(), "{}", plan.name);
                    assert!(plan.gap() <= 4.);
                    assert!(
                        items[..i]
                            .iter()
                            .all(|other| other.zones != plan.zones && other.name != plan.name)
                    );
                    assert!(plan.fits(screen));
                    for z in &plan.zones {
                        let [x, y, width, height] = z.frame(screen, plan.gap());
                        assert!(
                            x >= 0. && y >= 0. && x + width <= screen.w && y + height <= screen.h
                        );
                        for (axis, start, span) in [(0, x, width), (1, y, height)] {
                            if z.end(axis) > 99.999999 {
                                assert_eq!(start + span + plan.gap(), screen.size(axis));
                            } else {
                                for other in &plan.zones {
                                    if (other.start(axis) - z.end(axis)).abs() < 1e-7 {
                                        assert_eq!(
                                            start + span + plan.gap(),
                                            other.frame(screen, plan.gap())[axis]
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                for f in [Format::KZones, Format::Magnetile, Format::PlasmaZones] {
                    let exported = items
                        .iter()
                        .map(|plan| plan.for_export(f, true))
                        .collect::<Vec<_>>();
                    assert_eq!(
                        decode(&serde_json::to_vec(&exported).unwrap(), false).unwrap(),
                        items
                    );
                }
            }
        }
    }
}

#[test]
fn double_studio_has_no_unused_strip() {
    let l = crate::designs::compact(S).remove(12);
    let frames: Vec<_> = l
        .zones
        .iter()
        .map(|z| physical(z.frame(S, l.gap()), 1.25))
        .collect();
    assert_eq!(
        frames,
        [
            [0., 0., 2304., 2160.],
            [2304., 0., 3072., 2160.],
            [5376., 0., 2304., 1188.],
            [5376., 1188., 2304., 972.]
        ]
    );
}

#[test]
fn icon_gap_respects_global_padding_and_does_not_change_other_zones() {
    let mut layout = templates(3).remove(2);
    layout.align_edges(S);
    let original = layout.clone();
    let pair = IconPair {
        before: 0,
        after: 1,
        axis: 0,
    };
    assert!(layout.icon_gap(S).is_none());
    assert!(
        !layout
            .icon_pairs(S)
            .iter()
            .any(|p| p.before == 0 && p.after == 2)
    );
    for (x, w) in [(1500., 180.), (0., 100.), (1e5, 1e5)] {
        layout.set_icon_gap(S, pair, x, w);
        assert!(layout.fits(S));
        let gap = layout.icon_gap(S).unwrap();
        let (actual_x, actual_w) = (gap.position, gap.width);
        let frames = crate::placement::frames(&layout, S, [0, 0]).unwrap();
        assert_eq!(frames[0].x + frames[0].w, actual_x as i32);
        assert_eq!(frames[1].x, (actual_x + actual_w) as i32);
        assert_eq!(layout.zones[2..], original.zones[2..]);
    }
    layout.choose_icon_gap(S, None, 164.);
    assert!(layout.is_grid());
    assert_eq!(
        crate::placement::frames(&layout, S, [0, 0]),
        crate::placement::frames(&original, S, [0, 0])
    );
    let mut mosaic = templates(4).remove(4);
    let before = mosaic.clone();
    assert!(mosaic.icon_gap(S).is_none());
    mosaic.set_icon_gap(S, pair, 1000., 164.);
    assert_eq!(mosaic, before);
}

#[test]
fn dragging_the_icon_gap_moves_only_the_two_facing_edges_and_can_be_undone() {
    let mut h = Harness::new(false);
    let s = Screen { w: 1920., h: 1080. };
    h.editor.layout.set_icon_gap(
        s,
        IconPair {
            before: 0,
            after: 1,
            axis: 0,
        },
        450.,
        140.,
    );
    let before = h.editor.layout.clone();
    h.gesture([520., 600.], [575., 600.], Modifiers::NONE);
    let gap = h.editor.layout.icon_gap(s).unwrap();
    assert_eq!([gap.position, gap.width], [505., 140.]);
    assert_eq!(h.editor.layout.zones[2..], before.zones[2..]);
    h.pointer(
        [520., 600.],
        [520., 600.],
        Modifiers::NONE,
        PointerButton::Secondary,
    );
    assert_eq!(h.editor.layout, before);
}

#[test]
fn mosaic_gap_switches_pairs_and_axes_without_leaving_a_hole() {
    let mut layout = templates(4).remove(4);
    layout.align_edges(S);
    let original = layout.clone();
    let vertical = IconPair {
        before: 0,
        after: 2,
        axis: 0,
    };
    let horizontal = IconPair {
        before: 2,
        after: 3,
        axis: 1,
    };
    assert_eq!(layout.icon_pairs(S).len(), 4);
    layout.choose_icon_gap(S, Some(vertical), 164.);
    let gap = layout.icon_gap(S).unwrap();
    assert_eq!(gap.pair, vertical);
    assert_eq!(
        gap.frame()[3],
        original.zones[0].frame(S, original.gap())[3]
    );
    assert_eq!(layout.zones[1], original.zones[1]);
    assert_eq!(layout.zones[3], original.zones[3]);
    layout.set_icon_gap(S, vertical, 1500., 185.);
    layout.choose_icon_gap(S, Some(horizontal), 164.);
    let gap = layout.icon_gap(S).unwrap();
    assert_eq!(gap.pair, horizontal);
    assert_eq!(gap.width, 185.);
    assert_eq!(layout.zones[..2], original.zones[..2]);
    let file = serde_json::to_vec(&[&layout]).unwrap();
    let saved = decode(&file, false).unwrap().remove(0);
    assert_eq!(saved.icon_gap(S).unwrap().pair, horizontal);
    assert_eq!(saved.without_icon_gap(S), original);
}

#[test]
fn every_tiled_design_offers_only_usable_icon_gaps() {
    for screen in [S, Screen { w: 1080., h: 1920. }] {
        for layout in crate::designs::compact(screen) {
            let pairs = layout.icon_pairs(screen);
            assert!(!pairs.is_empty(), "{}", layout.name);
            for pair in pairs {
                let mut edited = layout.clone();
                edited.choose_icon_gap(screen, Some(pair), 164.);
                for position in [0., 100_000.] {
                    edited.set_icon_gap(screen, pair, position, 164.);
                    let gap = edited.icon_gap(screen).unwrap();
                    assert_eq!(gap.width, 164.);
                    assert_eq!(gap.pair, pair);
                    assert!(edited.fits(screen));
                    let frames = crate::placement::frames(&edited, screen, [0, 0]).unwrap();
                    assert_eq!(frames.len(), layout.zones.len());
                    let [x, y, w, h] = gap.frame().map(|n| n as i32);
                    for (i, f) in frames.iter().enumerate() {
                        assert!(f.x + f.w <= x || f.x >= x + w || f.y + f.h <= y || f.y >= y + h);
                        if i != pair.before && i != pair.after {
                            assert_eq!(layout.zones[i], edited.zones[i]);
                        }
                        for t in &frames[..i] {
                            assert!(
                                f.x + f.w <= t.x
                                    || f.x >= t.x + t.w
                                    || f.y + f.h <= t.y
                                    || f.y >= t.y + t.h
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn basic_layouts_offer_visible_pairs_even_in_a_cascade() {
    for mut layout in templates(4) {
        layout.align_edges(S);
        let pairs = layout.icon_pairs(S);
        if layout.zones.len() == 1 {
            assert!(pairs.is_empty());
            continue;
        }
        assert!(!pairs.is_empty(), "{}", layout.name);
        for pair in pairs {
            let mut draft = layout.clone();
            draft.choose_icon_gap(S, Some(pair), 164.);
            for position in [0., 10_000.] {
                draft.set_icon_gap(S, pair, position, 164.);
                assert!(draft.fits(S));
                let [x, y, w, h] = draft.icon_gap(S).unwrap().frame();
                for zone in &draft.zones {
                    let [l, t, width, height] = zone.frame(S, draft.gap());
                    assert!(l >= x + w || l + width <= x || t >= y + h || t + height <= y);
                }
            }
            let restored = draft.without_icon_gap(S);
            assert_eq!(
                crate::placement::frames(&restored, S, [0; 2]),
                crate::placement::frames(&layout, S, [0; 2])
            );
        }
    }
}

#[test]
fn horizontal_gap_moves_vertically_and_survives_renumbering() {
    let mut h = Harness::new(false);
    let s = Screen { w: 1920., h: 1080. };
    let mut layout = templates(3).remove(3);
    let pair = IconPair {
        before: 1,
        after: 2,
        axis: 1,
    };
    layout.set_icon_gap(s, pair, 650., 120.);
    h.editor.layout = layout;
    h.gesture([325., 710.], [340., 750.], Modifiers::NONE);
    let gap = h.editor.layout.icon_gap(s).unwrap();
    assert_eq!([gap.position, gap.width], [690., 120.]);
    h.editor.layout.forget_window(0);
    h.editor.layout.zones.remove(0);
    assert_eq!(
        h.editor.layout.icon_gap(s).unwrap().pair,
        IconPair {
            before: 0,
            after: 1,
            axis: 1
        }
    );
}

#[test]
fn language_follows_the_system_preferences() {
    use crate::language::{Language::*, preferred_language};
    assert_eq!(preferred_language(["de_AT.UTF-8:en", "en_US"]), German);
    assert_eq!(preferred_language(["", "C.UTF-8", "de_DE.UTF-8"]), German);
    assert_eq!(preferred_language(["fr:de-CH:en"]), French);
    assert_eq!(preferred_language(["it:de-CH:en"]), German);
    assert_eq!(preferred_language(["en_GB:de", "de_DE"]), English);
    assert_eq!(preferred_language(["en_US.UTF-8", "de_DE"]), English);
    assert_eq!(preferred_language(["es_MX.UTF-8"]), Spanish);
    assert_eq!(preferred_language(["FR-ca"]), French);
    assert_eq!(preferred_language(["C", ""]), English);
    assert_eq!(preferred_language(["ja_JP"]), English);
}

#[test]
fn desktop_palette_and_system_theme_switch_both_ways() {
    let ctx = Context::default();
    let dark = look::Theme::from_palette(
        "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=250,250,250",
        Some(egui::Theme::Light),
    );
    let light = look::Theme::from_palette(
        "[Colors:Window]\nBackgroundNormal=239,240,241\nForegroundNormal=35,38,41",
        Some(egui::Theme::Dark),
    );
    assert!(dark.dark && !light.dark);
    for theme in [light, dark, light] {
        theme.setup(&ctx);
        assert_eq!(ctx.global_style().visuals.dark_mode, theme.dark);
        assert!((theme.ink.intensity() - theme.panel.intensity()).abs() > 0.5);
    }
    assert!(look::Theme::from_palette("", Some(egui::Theme::Dark)).dark);
    assert!(!look::Theme::from_palette("", Some(egui::Theme::Light)).dark);
}

pub(crate) fn review_fixture() -> (Context, crate::App) {
    use crate::{App, Source};
    let display = Display {
        name: "Display".into(),
        screen: S,
        resolution: S,
        dpi: None,
        scale: 1.,
    };
    let ctx = Context::default();
    look::fonts(&ctx);
    let theme = look::Theme::read(&ctx);
    theme.setup(&ctx);
    let app = App {
        theme,
        displays: vec![display],
        monitor: 0,
        live: templates(3),
        setup: None,
        saved: vec![],
        imported: vec![],
        presets: templates(3),
        designs: vec![],
        group: None,
        count: 3,
        selected: Source::Preset(2),
        editor: None,
        reviewing: false,
        dialog: None,
        status: String::new(),
        transfer: None,
        updated: std::time::Instant::now(),
        fullscreen: false,
        allow_close: false,
    };
    (ctx, app)
}

fn navigation_frame(ctx: &Context, app: &mut crate::App, events: Vec<Event>) -> egui::FullOutput {
    let (w, h) = if app.editor_fullscreen() {
        (6144., 1728.)
    } else {
        (910., 620.)
    };
    let input = RawInput {
        screen_rect: Some(look::at(0., 0., w, h)),
        events,
        ..Default::default()
    };
    without_textures(ctx.run_ui(input, |ui| app.update(ui).unwrap()))
}

fn navigation_key(ctx: &Context, app: &mut crate::App, key: egui::Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        navigation_frame(
            ctx,
            app,
            vec![
                Event::ModifiersChanged(modifiers),
                Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                },
            ],
        );
    }
}

pub(crate) fn click_label(ctx: &Context, app: &mut crate::App, label: &str) -> egui::Pos2 {
    // Let egui measure the floating palette, then use its actual on-screen label.
    for _ in 0..2 {
        navigation_frame(ctx, app, vec![]);
    }
    let output = navigation_frame(ctx, app, vec![]);
    let pos = output
        .shapes
        .iter()
        .find_map(|s| {
            if let egui::Shape::Text(t) = &s.shape
                && t.galley.text().starts_with(label)
                && s.clip_rect.contains_rect(t.visual_bounding_rect())
            {
                return Some(t.visual_bounding_rect().center());
            }
            None
        })
        .unwrap_or_else(|| panic!("Missing or clipped button: {label}"));
    click_at(ctx, app, pos);
    pos
}

fn click_at(ctx: &Context, app: &mut crate::App, pos: egui::Pos2) {
    navigation_frame(ctx, app, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        navigation_frame(
            ctx,
            app,
            vec![Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            }],
        );
    }
}

#[test]
fn editor_dropdown_chooses_and_removes_the_gap_on_a_mosaic() {
    let (ctx, mut app) = review_fixture();
    app.presets = templates(4);
    app.selected = crate::Source::Preset(4);
    app.edit();
    let original = app.pending_layout().clone();
    let none = crate::tr("None", "Keine");
    let and = crate::tr("and", "und");
    let vertical = &format!("1 {and} 3 · {}", crate::tr("vertical", "senkrecht"));
    let horizontal = &format!("3 {and} 4 · {}", crate::tr("horizontal", "waagerecht"));
    click_label(&ctx, &mut app, none);
    click_label(&ctx, &mut app, vertical);
    assert_eq!(
        app.pending_layout().icon_gap(S).unwrap().pair,
        IconPair {
            before: 0,
            after: 2,
            axis: 0
        }
    );
    click_label(&ctx, &mut app, vertical);
    click_label(&ctx, &mut app, horizontal);
    assert_eq!(
        app.pending_layout().icon_gap(S).unwrap().pair,
        IconPair {
            before: 2,
            after: 3,
            axis: 1
        }
    );
    click_label(&ctx, &mut app, horizontal);
    click_label(&ctx, &mut app, none);
    assert_eq!(app.pending_layout(), &original);
}

#[test]
fn review_buttons_round_trip_with_tools_open_and_collapsed() {
    let (ctx, mut app) = review_fixture();
    app.edit();
    let original = app.pending_layout().clone();
    navigation_frame(&ctx, &mut app, vec![]);
    click_at(&ctx, &mut app, pos2(450., 600.));
    let draft = app.pending_layout().clone();
    assert_eq!(draft.zones.len(), original.zones.len() + 1);
    for collapsed in [false, true] {
        if collapsed {
            navigation_key(&ctx, &mut app, egui::Key::F2, Modifiers::NONE);
        }
        let button = click_label(&ctx, &mut app, crate::action_label());
        assert!((button.x - S.w as f32 * 0.5).abs() < 300., "{button:?}");
        assert!(app.reviewing && app.dialog.is_none());
        assert_eq!(app.pending_layout(), &draft);
        click_label(
            &ctx,
            &mut app,
            crate::tr("Back to editor", "Zurück zum Editor"),
        );
        assert!(!app.reviewing && app.editor_fullscreen());
        assert_eq!(app.pending_layout(), &draft);
        assert!(app.saved.is_empty() && !app.allow_close);
    }
    navigation_key(&ctx, &mut app, egui::Key::Z, Modifiers::COMMAND);
    assert_eq!(app.pending_layout(), &original);
}

#[test]
fn shortcut_reviews_a_draft_and_escape_leaves_fullscreen_without_discard() {
    use egui::Key;
    let (ctx, mut app) = review_fixture();
    app.edit();
    app.editor.as_mut().unwrap().layout.name = "Draft".into();
    let draft = app.pending_layout().clone();
    navigation_key(&ctx, &mut app, Key::F2, Modifiers::NONE);
    for full in [true, false] {
        navigation_key(&ctx, &mut app, Key::Enter, Modifiers::COMMAND);
        assert!(app.reviewing && app.dialog.is_none());
        navigation_key(&ctx, &mut app, Key::Escape, Modifiers::NONE);
        assert!(!app.reviewing && app.dialog.is_none());
        assert_eq!(app.editor_fullscreen(), full);
        assert_eq!(app.pending_layout(), &draft);
        if full {
            navigation_key(&ctx, &mut app, Key::Escape, Modifiers::NONE);
            assert!(!app.editor_fullscreen() && app.dialog.is_none());
        }
    }
    navigation_key(&ctx, &mut app, Key::Escape, Modifiers::NONE);
    assert!(matches!(app.dialog, Some(crate::Dialog::Discard(false))));
    navigation_key(&ctx, &mut app, Key::Enter, Modifiers::COMMAND);
    assert!(!app.reviewing && app.saved.is_empty() && !app.allow_close);
    assert_eq!(app.pending_layout(), &draft);
}

#[test]
fn shortcut_never_confirms_or_bypasses_an_invalid_draft() {
    let (ctx, mut app) = review_fixture();
    app.edit();
    app.editor.as_mut().unwrap().layout.name.clear();
    navigation_key(&ctx, &mut app, egui::Key::F2, Modifiers::NONE);
    navigation_key(&ctx, &mut app, egui::Key::Enter, Modifiers::COMMAND);
    assert!(!app.reviewing && app.dialog.is_none() && app.editor_fullscreen());
    assert!(app.saved.is_empty() && app.pending_layout().name.is_empty());
}

#[test]
fn cancel_apply_keeps_the_edited_layout_and_library_unchanged() {
    let (ctx, mut app) = review_fixture();
    let before = app.live.clone();
    app.edit();
    assert!(app.editor_fullscreen());
    app.editor.as_mut().unwrap().layout.name = "Draft".into();
    assert_eq!(app.pending_layout().name, "Draft");
    assert_ne!(app.plan(app.selected).name, "Draft");
    {
        app.apply().unwrap();
        assert!(app.reviewing && app.dialog.is_none());
        navigation_frame(&ctx, &mut app, vec![]);
        navigation_key(&ctx, &mut app, egui::Key::Escape, Modifiers::NONE);
        assert!(!app.reviewing && app.dialog.is_none());
        assert!(app.editor_fullscreen());
        assert!(!app.busy() && !app.allow_close);
    }
    assert!(app.saved.is_empty());
    assert_eq!(app.live, before);
    assert_eq!(app.editor.unwrap().layout.name, "Draft");
}

#[test]
fn confirmation_text_is_covered_in_german_and_english() {
    let ctx = Context::default();
    look::fonts(&ctx);
    let _ = without_textures(ctx.run_ui(RawInput::default(), |ui| {
        ui.fonts_mut(|fonts| {
            for id in [look::text(17.), look::bold(26.)] {
                let sample = concat!(
                    "Layout übernehmen… Bedienungshilfen öffnen… Abbrechen OK ",
                    "Apply layout… Cancel Allow window control… Fensterzugriff erlauben… ÄÖÜäöüß + 123 × · „“”",
                );
                for c in sample.chars() {
                    assert!(fonts.has_glyph(&id, c), "Missing {c} in {id:?}");
                }
            }
        });
    }));
}

#[test]
fn only_a_confirmed_transfer_quits() {
    for success in [true, false] {
        let (ctx, mut app) = review_fixture();
        let (tx, rx) = std::sync::mpsc::channel();
        app.transfer = Some(rx);
        let check = |app: &mut crate::App| {
            let frame =
                without_textures(ctx.run_ui(RawInput::default(), |ui| app.progress(ui.ctx())));
            frame.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .contains(&egui::ViewportCommand::Close)
        };
        assert!(!check(&mut app));
        assert!(app.busy());
        if success {
            tx.send(Ok(())).unwrap();
        }
        drop(tx);
        assert_eq!(check(&mut app), success);
        assert_eq!(app.allow_close, success);
        assert_eq!(app.dialog.is_some(), !success);
        assert!(!app.busy());
    }
}

#[test]
fn language_preference_is_local_and_round_trips() {
    use crate::language::Language;
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("settings");
    assert_eq!(storage::load_language(&dir).unwrap(), Language::Auto);
    assert!(!dir.exists());
    for lang in Language::ALL {
        storage::save_language(&dir, lang).unwrap();
        assert_eq!(storage::load_language(&dir).unwrap(), lang);
    }
    std::fs::write(dir.join("language"), "unknown").unwrap();
    assert!(storage::load_language(&dir).is_err());
    assert_eq!(std::fs::read_dir(dir).unwrap().count(), 1);
}

#[test]
fn plasma_gaps_scale_once_and_round_trip_without_changing_other_layouts() {
    let (_, mut app) = review_fixture();
    for scale in [1., 1.25, 1.5, 2.] {
        app.displays[0].scale = scale;
        app.displays[0].resolution = Screen {
            w: S.w * scale,
            h: S.h * scale,
        };
        app.choose_monitor(0);
        let template = &app.designs[crate::designs::ICON_INDEX];
        let gap = template.icon_gap(S).unwrap();
        assert_eq!(gap.width, 131.);
        let first = physical(template.zones[0].frame(S, 0.), scale);
        let second = physical(template.zones[1].frame(S, 0.), scale);
        let pixels = physical(gap.frame(), scale);
        assert_eq!(first[0] + first[2], pixels[0]);
        assert_eq!(pixels[0] + pixels[2], second[0]);
        let mut edited = template.clone();
        let pair = IconPair {
            before: 2,
            after: 3,
            axis: 1,
        };
        edited.choose_icon_gap(S, Some(pair), 131.);
        let activated = crate::plasma::activate(&app.live, &edited);
        let decoded = decode(&serde_json::to_vec(&activated).unwrap(), false).unwrap();
        assert_eq!(decoded[0], edited);
        assert_eq!(decoded[0].icon_gap(S).unwrap().pair, pair);
        assert_eq!(decoded[1..], app.live[1..]);
        let clean = edited.for_export(Format::KZones, true);
        let json = serde_json::to_value(&clean).unwrap();
        assert!(json.get("tilyIconGap").is_none());
        assert_eq!(clean.zones, edited.zones);
    }
}
