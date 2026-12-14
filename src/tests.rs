use crate::{
    editor::{Editor, physical},
    look,
    model::{Format, Layout, Screen, Zone, decode, templates},
    plasma::{self, Display},
};
use eframe::egui::{self, Context, Event, Modifiers, PointerButton, RawInput, pos2};
use serde_json::json;

const S: Screen = Screen { w: 6144., h: 1728. };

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
    plasma::export(&file, &layouts).unwrap();
    assert_eq!(plasma::import(&file).unwrap(), layouts);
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
    fn step(&mut self, events: Vec<Event>, modifiers: Modifiers) {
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
        let _ = self.ctx.run_ui(input, |ui| {
            self.editor.show(ui, &display, self.theme, false);
        });
    }
    fn gesture(&mut self, start: [f32; 2], end: [f32; 2], mods: Modifiers) {
        let (p, q) = (start.into(), end.into());
        let button = |pos, pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: mods,
        };
        self.step(vec![Event::PointerMoved(p)], mods);
        self.step(vec![button(p, true)], mods);
        self.step(vec![Event::PointerMoved(q)], mods);
        self.step(vec![button(q, false)], mods);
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
fn language_follows_the_system_preferences() {
    use crate::language::prefers_german;
    assert!(prefers_german(["de_AT.UTF-8:en", "en_US"]));
    assert!(prefers_german(["", "C.UTF-8", "de_DE.UTF-8"]));
    assert!(prefers_german(["fr:de-CH:en"]));
    assert!(!prefers_german(["en_GB:de", "de_DE"]));
    assert!(!prefers_german(["en_US.UTF-8", "de_DE"]));
    assert!(!prefers_german(["es_ES"]));
    assert!(!prefers_german(["C", ""]));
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

#[test]
fn application_and_desktop_icons_decode_with_transparency() {
    let app = crate::look::icon();
    let desktop =
        eframe::icon_data::from_png_bytes(include_bytes!("../icons/tily-vle-512.png")).unwrap();
    for (icon, size) in [(app, 256), (desktop, 512)] {
        assert_eq!((icon.width, icon.height), (size, size));
        let side = size as usize;
        let alpha = |x: usize, y: usize| icon.rgba[(y * side + x) * 4 + 3];
        for x in [0, side - 1] {
            for y in [0, side - 1] {
                assert_eq!(alpha(x, y), 0);
            }
        }
        let visible = icon
            .rgba
            .chunks_exact(4)
            .filter(|pixel| pixel[3] >= 240)
            .count();
        assert!(visible > side * side * 3 / 4);
    }
}
