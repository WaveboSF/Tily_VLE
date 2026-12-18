use crate::model::{Layout as Plan, Screen};
use eframe::egui::*;
use std::fs;

pub fn fonts(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    let mut faces = defs.families[&FontFamily::Proportional].clone();
    for weight in ["Regular", "Bold"] {
        let path = format!("/usr/share/fonts/truetype/noto/NotoSans-{weight}.ttf");
        if let Ok(bytes) = fs::read(path) {
            defs.font_data
                .insert(weight.into(), FontData::from_owned(bytes).into());
            faces.insert(0, weight.into());
        }
        let family = if weight == "Regular" {
            FontFamily::Proportional
        } else {
            FontFamily::Name("heading".into())
        };
        defs.families.insert(family, faces.clone());
    }
    ctx.set_fonts(defs);
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("heading".into()))
}
pub fn text(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t)
}
pub fn at(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn label(p: &Painter, pos: Pos2, s: &str, f: FontId, c: Color32) {
    p.text(pos, Align2::LEFT_CENTER, s, f, c);
}
pub fn fit(r: Rect, screen: Screen) -> Rect {
    let size = vec2(screen.w as f32, screen.h as f32);
    Rect::from_center_size(
        r.center(),
        size * (r.width() / size.x).min(r.height() / size.y),
    )
}
pub fn pixel_rect(area: Rect, screen: Screen, frame: [f64; 4]) -> Rect {
    let scale = area.size() / vec2(screen.w as f32, screen.h as f32);
    Rect::from_min_size(
        area.min + scale * vec2(frame[0] as f32, frame[1] as f32),
        scale * vec2(frame[2] as f32, frame[3] as f32),
    )
}

#[derive(Clone, Copy, PartialEq)]
pub struct Theme {
    pub bg: Color32,
    pub panel: Color32,
    pub edge: Color32,
    pub accent: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub dark: bool,
}
pub fn config() -> std::path::PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        })
}

impl Theme {
    pub fn read(ctx: &Context) -> Self {
        let ini = fs::read_to_string(config().join("kdeglobals")).unwrap_or_default();
        Self::from_palette(&ini, ctx.system_theme())
    }

    pub(crate) fn from_palette(ini: &str, system: Option<eframe::egui::Theme>) -> Self {
        let color = |group: &str, key: &str, default: Color32| {
            let Some((_, tail)) = ini.split_once(group) else {
                return default;
            };
            let Some(line) = tail
                .lines()
                .take_while(|l| !l.starts_with('['))
                .find_map(|s| s.strip_prefix(key))
            else {
                return default;
            };
            let rgb: Vec<u8> = line.split(',').filter_map(|s| s.parse().ok()).collect();
            if rgb.len() >= 3 {
                Color32::from_rgb(rgb[0], rgb[1], rgb[2])
            } else {
                default
            }
        };
        let bg = color(
            "[Colors:Window]",
            "BackgroundNormal=",
            if system == Some(eframe::egui::Theme::Light) {
                Color32::from_rgb(239, 240, 241)
            } else {
                Color32::from_rgb(32, 35, 38)
            },
        );
        let dark = bg.intensity() < 0.5;
        let mut ink = color(
            "[Colors:Window]",
            "ForegroundNormal=",
            if dark { Color32::WHITE } else { Color32::BLACK },
        );
        if (ink.intensity() - bg.intensity()).abs() < 0.42 {
            ink = if dark { Color32::WHITE } else { Color32::BLACK };
        }
        let bg = if dark {
            mix(bg, Color32::from_rgb(6, 10, 30), 0.89)
        } else {
            bg
        };
        let panel = if dark {
            Color32::from_rgb(33, 47, 73)
        } else {
            mix(bg, ink, 0.025)
        };
        let accent = color(
            "[Colors:Selection]",
            "BackgroundNormal=",
            Color32::from_rgb(65, 168, 242),
        );
        let accent = if dark {
            mix(accent, Color32::from_rgb(0, 222, 255), 0.75)
        } else {
            mix(accent, Color32::BLACK, 0.45)
        };
        Self {
            bg,
            panel,
            ink,
            muted: mix(bg, ink, 0.72),
            edge: if dark {
                Color32::from_rgb(45, 76, 126)
            } else {
                mix(bg, ink, 0.16)
            },
            accent,
            dark,
        }
    }
    pub fn setup(self, ctx: &Context) {
        ctx.set_theme(if self.dark {
            ThemePreference::Dark
        } else {
            ThemePreference::Light
        });
        let mut v = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        v.panel_fill = self.bg;
        v.window_fill = self.panel;
        if self.dark {
            v.widgets.inactive.bg_fill = Color32::from_rgb(37, 54, 82);
            v.widgets.inactive.weak_bg_fill = v.widgets.inactive.bg_fill;
            v.widgets.hovered.weak_bg_fill = Color32::from_rgb(43, 75, 113);
            v.widgets.inactive.bg_stroke = Stroke::new(1., self.edge);
            v.extreme_bg_color = Color32::from_rgb(9, 17, 37);
            v.text_edit_bg_color = Some(v.extreme_bg_color);
        }
        v.override_text_color = Some(self.ink);
        v.selection.bg_fill = mix(self.panel, self.accent, 0.45);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, self.accent);
        v.widgets.active.bg_stroke = Stroke::new(1.5, self.accent);
        ctx.set_visuals(v);
        ctx.global_style_mut(|s| {
            s.spacing.item_spacing = vec2(9., 9.);
            s.spacing.button_padding = vec2(12., 7.);
            s.spacing.interact_size.y = 32.;
            s.text_styles.insert(TextStyle::Body, text(14.));
            s.text_styles.insert(TextStyle::Button, text(14.));
            s.text_styles.insert(TextStyle::Heading, bold(20.));
        });
    }

    pub fn raised(self, p: &Painter, r: Rect, fill: Color32, edge: Color32, radius: u8) {
        p.rect_filled(
            r.translate(vec2(0., 2.)),
            radius,
            Color32::from_black_alpha(35),
        );
        p.rect_filled(r, radius, fill);
        p.add(metal(p, r, radius));
        p.rect_stroke(r, radius, Stroke::new(1., edge), StrokeKind::Inside);
        p.hline(
            r.left() + radius as f32..=r.right() - radius as f32,
            r.top() + 1.3,
            Stroke::new(1., Color32::from_white_alpha(17)),
        );
    }

    pub fn button(self, ui: &mut Ui, r: Rect, title: &str, primary: bool) -> Response {
        let resp = ui
            .interact(
                r,
                ui.make_persistent_id((title, r.left() as i32, r.top() as i32)),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        let mut fill = if primary {
            if self.dark {
                Color32::from_rgb(7, 128, 63)
            } else {
                self.accent
            }
        } else {
            mix(self.panel, self.ink, 0.045)
        };
        let hover = resp.hovered() || resp.has_focus();
        if hover {
            fill = mix(
                fill,
                if primary { Color32::WHITE } else { self.accent },
                0.16,
            );
        }
        if resp.is_pointer_button_down_on() {
            fill = mix(fill, Color32::BLACK, 0.13);
        }
        let ink = if primary {
            if !self.dark && fill.intensity() > 0.51 {
                Color32::from_rgb(8, 27, 42)
            } else {
                Color32::WHITE
            }
        } else {
            self.ink
        };
        self.raised(
            ui.painter(),
            r,
            fill,
            if hover {
                self.accent
            } else if primary {
                fill
            } else {
                self.edge
            },
            7,
        );
        if resp.has_focus() {
            ui.painter().rect_stroke(
                r.expand(3.),
                9,
                Stroke::new(1.5, self.ink),
                StrokeKind::Outside,
            );
        }
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            title,
            if r.height() >= 44. {
                if primary { bold(17.) } else { text(17.) }
            } else if primary {
                bold(14.)
            } else {
                text(14.)
            },
            ink,
        );
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), title));
        resp
    }

    pub fn preview(
        self,
        p: &Painter,
        r: Rect,
        l: &Plan,
        screen: Screen,
        large: bool,
        selected: bool,
    ) {
        let r = fit(r, screen);
        let base = if self.dark {
            Color32::from_rgb(14, 24, 34)
        } else {
            Color32::from_rgb(213, 225, 237)
        };
        p.rect_filled(r, 5, base);
        let p = p.with_clip_rect(r.intersect(p.clip_rect()));
        if let Some(gap) = l.icon_gap(screen) {
            let column = pixel_rect(r, screen, gap.frame());
            let ink = if self.dark {
                Color32::from_rgb(255, 202, 107)
            } else {
                Color32::from_rgb(148, 88, 8)
            };
            p.rect_filled(column, 0, mix(base, ink, 0.18));
            let size = (column.size()[gap.pair.axis] * 0.66).clamp(1., 7.);
            for i in 0..5 {
                let mut center = column.center();
                let along = 1 - gap.pair.axis;
                center[along] = column.min[along] + column.size()[along] * (0.12 + i as f32 * 0.19);
                p.rect_filled(Rect::from_center_size(center, Vec2::splat(size)), 1, ink);
            }
        }
        for (i, z) in l.zones.iter().enumerate() {
            let mut b = pixel_rect(r, screen, z.frame(screen, l.gap()));
            if !b.is_positive() {
                continue;
            }
            if !large {
                b = b.shrink(1.);
                if b.width() < 1. {
                    b.set_width(1.);
                }
            }
            let tint = if selected {
                self.accent
            } else {
                mix(self.accent, self.muted, 0.52)
            };
            let color = mix(base, tint, if large { 0.39 } else { 0.70 });
            let radius = if b.width() > 18. { 3 } else { 0 };
            p.rect(b, radius, color, Stroke::new(1., tint), StrokeKind::Inside);
            if large && b.width() >= 8. && b.height() >= 16. {
                let font = if b.width() > 44. && b.height() > 40. {
                    bold(21.)
                } else {
                    bold(b.width().min(12.))
                };
                p.text(
                    b.center(),
                    Align2::CENTER_CENTER,
                    (i + 1).to_string(),
                    font,
                    if self.dark {
                        Color32::WHITE
                    } else {
                        Color32::BLACK
                    },
                );
            }
        }
    }
}

pub fn logo(p: &Painter, r: Rect, c: Color32) {
    let a = r.left();
    let b = r.top();
    let s = r.width() / 32.;
    for (x, y, w, h, t) in [
        (0., 1., 11., 30., 0.),
        (14., 1., 18., 12., 0.22),
        (14., 16., 18., 15., 0.43),
    ] {
        p.rect_filled(
            at(a + x * s, b + y * s, w * s, h * s),
            3,
            mix(c, Color32::WHITE, t),
        );
    }
}

pub fn icon() -> IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../icons/tily-vle-256.png"))
        .expect("Invalid embedded icon")
}

pub(crate) fn brushing() -> ColorImage {
    const W: usize = 1024;
    const H: usize = 256;
    let mut counter = 0x293d1b32u32;
    let mut sample = || {
        counter ^= counter << 13;
        counter ^= counter >> 17;
        counter ^= counter << 5;
        (counter >> 8) as f32 / 16777216.
    };
    let mut values = vec![0.0f32; W * H];
    for (count, len, spread, weight) in
        [(165, 480, 12, 4.0), (1600, 180, 3, 3.8), (6400, 65, 1, 3.1)]
    {
        for _ in 0..count {
            let x = (sample() * W as f32) as i32;
            let y = (sample() * H as f32) as i32;
            let radius = 1 + (sample() * len as f32) as i32;
            let intensity = weight * (sample() * 2. - 1.);
            for j in -spread + 1..spread {
                let v = 1. - (j as f32 / spread as f32).powi(2);
                let row = (y + j).rem_euclid(H as i32) as usize * W;
                for i in -radius..=radius {
                    let u = 1. - (i as f32 / radius as f32).powi(2);
                    let col = (x + i).rem_euclid(W as i32) as usize;
                    values[row + col] += intensity * (u * v).powi(2);
                }
            }
        }
    }
    ColorImage::new(
        [W, H],
        values
            .into_iter()
            .map(|value| {
                if value > 0. {
                    Color32::from_white_alpha((value * 1.35).min(23.) as u8)
                } else {
                    Color32::from_black_alpha((-value * 4.).min(65.) as u8)
                }
            })
            .collect(),
    )
}

pub fn metal(p: &Painter, r: Rect, radius: u8) -> Shape {
    let key = Id::unique("tily-studio-metal");
    let (brush, light) = p
        .ctx()
        .data(|d| d.get_temp::<(TextureHandle, TextureHandle)>(key))
        .unwrap_or_else(|| {
            let brush = p
                .ctx()
                .load_texture("grain", brushing(), TextureOptions::NEAREST_REPEAT);
            let sheen = ColorImage::new(
                [1, 128],
                (0..128)
                    .map(|i| {
                        let y = i as f32 / 127.;
                        if y < 0.44 {
                            Color32::from_white_alpha(((0.44 - y) * 38.) as u8)
                        } else {
                            Color32::from_black_alpha(((y - 0.44) * 122.) as u8)
                        }
                    })
                    .collect(),
            );
            let light = p.ctx().load_texture("sheen", sheen, TextureOptions::LINEAR);
            p.ctx()
                .data_mut(|d| d.insert_temp(key, (brush.clone(), light.clone())));
            (brush, light)
        });
    let pixels = (r.size() * p.ctx().pixels_per_point()).round();
    let offset = vec2(0., 0.);
    let uv = Rect::from_min_size(offset.to_pos2(), pixels / brush.size_vec2());
    let strength = if p.ctx().global_style().visuals.dark_mode {
        255
    } else {
        110
    };
    let layer = |tex: &TextureHandle, uv| {
        Shape::from(
            epaint::RectShape::filled(r, radius, Color32::from_white_alpha(strength))
                .with_texture(tex.id(), uv),
        )
    };
    Shape::Vec(vec![
        layer(&brush, uv),
        layer(&light, Rect::from_min_max(Pos2::ZERO, pos2(1., 1.))),
    ])
}
