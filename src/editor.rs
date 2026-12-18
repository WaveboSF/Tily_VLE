use crate::{
    look::{Theme, bold, fit, pixel_rect, text},
    model::{Divider, Layout as Plan, MAX_ZONES, Screen, Zone},
    storage::Display,
    tr,
};
use eframe::egui::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Stay,
    Cancel,
    Save,
    Apply,
}

#[derive(Clone)]
enum Target {
    Bar(Divider),
    Window(usize, [i8; 2]),
    IconGap(usize),
    Empty,
}

struct Drag {
    origin: Pos2,
    target: Target,
    before: Plan,
}

pub struct Editor {
    pub layout: Plan,
    pub replace: Option<usize>,
    pub grid: bool,
    pub full: bool,
    transparency: u8,
    physical: bool,
    show_tools: bool,
    current: usize,
    drag: Option<Drag>,
    merge: Vec<usize>,
    history: Vec<Plan>,
    redo: Vec<Plan>,
    draw: bool,
    divider: Option<usize>,
    pub original: Plan,
}

fn handle(r: Rect, pos: Pos2) -> [i8; 2] {
    let edge = |a: usize| {
        let tol = 8_f32.min(r.size()[a] * 0.28);
        if (pos[a] - r.min[a]).abs() <= tol {
            -1
        } else if (pos[a] - r.max[a]).abs() <= tol {
            1
        } else {
            0
        }
    };
    [edge(0), edge(1)]
}

fn grid_area(r: Rect, screen: Screen, gap: f64) -> Rect {
    let inset = r.size() * vec2((gap / screen.w) as f32, (gap / screen.h) as f32) * 0.5;
    r.shrink2(inset)
}

fn segment(r: Rect, d: &Divider) -> [Pos2; 2] {
    let point = |side: f64| {
        let (x, y) = if d.axis == 0 {
            (d.at, side)
        } else {
            (side, d.at)
        };
        r.min + r.size() * vec2(x as f32, y as f32) / 100.
    };
    [point(d.from), point(d.to)]
}

impl Editor {
    pub fn new(layout: Plan, grid: bool, replace: Option<usize>) -> Self {
        Self {
            original: layout.clone(),
            layout,
            grid,
            replace,
            current: 0,
            full: true,
            transparency: 50,
            physical: true,
            show_tools: true,
            merge: vec![],
            history: vec![],
            redo: vec![],
            drag: None,
            draw: false,
            divider: None,
        }
    }

    fn record(&mut self, before: Plan) {
        if before != self.layout {
            if self.history.len() >= 80 {
                self.history.remove(0);
            }
            self.history.push(before);
            self.redo.clear();
        }
    }

    fn undo(&mut self, redo: bool) {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.history)
        } else {
            (&mut self.history, &mut self.redo)
        };
        if let Some(l) = from.pop() {
            to.push(std::mem::replace(&mut self.layout, l));
            self.current = self.current.min(self.layout.zones.len().saturating_sub(1));
            self.merge.clear();
            self.divider = None;
            self.drag = None;
            if !self.layout.is_grid() {
                self.grid = false;
            }
        }
    }

    fn delete(&mut self) {
        if self.grid || self.layout.zones.is_empty() {
            return;
        }
        self.layout.forget_window(self.current);
        self.layout.zones.remove(self.current);
        self.current = self.current.min(self.layout.zones.len().saturating_sub(1));
    }

    fn add(&mut self, screen: Screen, width: f64, height: f64, at: Option<[f64; 2]>) {
        if self.layout.zones.len() >= MAX_ZONES {
            return;
        }
        let gap = self.layout.gap();
        let delta = (self.layout.zones.len() % 8) as f64 * 32.;
        let mut z = Zone::new(0., 0., 100., 100.);
        let at = at.unwrap_or([
            (screen.w - width) / 2. + delta,
            (screen.h - height) / 2. + delta,
        ]);
        for a in 0..2 {
            z.set_pixel(a + 2, [width, height][a], screen, gap);
            z.set_pixel(a, at[a], screen, gap);
        }
        self.current = self.layout.zones.len();
        self.layout.zones.push(z);
        self.draw = false;
    }

    fn hit(&self, r: Rect, screen: Screen, pos: Pos2, bars: &[Divider]) -> Target {
        if self.draw {
            return Target::Empty;
        }
        if let Some(gap) = self.layout.icon_gap(screen) {
            let rect = pixel_rect(r, screen, gap.frame());
            let axis = gap.pair.axis;
            let mut margin = Vec2::ZERO;
            margin[axis] = (rect.size()[axis] * 0.2).min(5.);
            if rect.shrink2(margin).contains(pos) {
                return Target::IconGap(axis);
            }
        }
        if self.grid {
            for d in bars {
                let [p, q] = segment(grid_area(r, screen, self.layout.gap()), d);
                if Rect::from_two_pos(p, q).expand(7.).contains(pos) {
                    return Target::Bar(d.clone());
                }
            }
        }
        let count = self.layout.zones.len();
        for i in std::iter::once(self.current)
            .filter(|_| count > 0)
            .chain((0..count).rev().filter(|&i| i != self.current))
        {
            let z = &self.layout.zones[i];
            let rect = pixel_rect(r, screen, z.frame(screen, self.layout.gap()));
            if rect.expand(if self.grid { 0. } else { 3. }).contains(pos) {
                return Target::Window(i, handle(rect, pos));
            }
        }
        Target::Empty
    }

    fn canvas(&mut self, ui: &mut Ui, display: &Display, theme: Theme, blocked: bool) {
        let s = display.screen;
        let outer = ui.max_rect();
        let r = fit(if self.full { outer } else { outer.shrink(16.) }, s);
        let p = ui.painter().clone();
        // The canvas and a zone each transmit the square root of the requested fraction.
        let opacity = 1. - (self.transparency as f32 / 100.).sqrt();
        if self.full {
            p.rect_filled(outer, 0, theme.bg.gamma_multiply(opacity));
        } else {
            p.rect_filled(outer, 0, theme.bg);
            p.rect_filled(
                r,
                0,
                if theme.dark {
                    Color32::from_rgb(7, 22, 42)
                } else {
                    Color32::from_rgb(230, 239, 250)
                },
            );
        }
        let response = ui.interact(r, Id::unique("canvas"), Sense::click_and_drag());
        if !blocked && self.drag.is_none() && response.clicked_by(PointerButton::Secondary) {
            self.undo(false);
        }
        let gap = self.layout.gap();
        let bars = if self.grid {
            self.layout.dividers()
        } else {
            vec![]
        };
        let pos = response
            .interact_pointer_pos()
            .or_else(|| response.hover_pos());
        let shift = ui.input(|i| i.modifiers.shift);
        let axis = usize::from(shift);
        let track = grid_area(r, s, gap);
        let reference = if self.grid { track } else { r };
        let pct = |point: Pos2, a: usize| {
            ((point[a] - reference.min[a]) / reference.size()[a]).clamp(0., 1.) as f64 * 100.
        };
        let min = |a: usize| (gap + 2.) * 100. / (s.size(a) - gap);
        let mut guide = None;
        let mut rubber = None;
        if let Some(pos) = pos {
            let target = self.hit(r, s, pos, &bars);
            if response.hovered() && self.drag.is_none() {
                let cursor = match &target {
                    Target::Bar(d) => {
                        if d.axis == 0 {
                            CursorIcon::ResizeHorizontal
                        } else {
                            CursorIcon::ResizeVertical
                        }
                    }
                    Target::Window(i, _) if self.grid => {
                        let z = &self.layout.zones[*i];
                        if pct(pos, axis) - z.start(axis) >= min(axis)
                            && z.end(axis) - pct(pos, axis) >= min(axis)
                        {
                            let mut a = pixel_rect(r, s, z.frame(s, gap)).min;
                            let mut b = pixel_rect(r, s, z.frame(s, gap)).max;
                            a[axis] = pos[axis];
                            b[axis] = pos[axis];
                            guide = Some([a, b]);
                        }
                        CursorIcon::Crosshair
                    }
                    Target::Window(_, edges) => match edges {
                        [0, 0] => CursorIcon::Grab,
                        [0, _] => CursorIcon::ResizeVertical,
                        [_, 0] => CursorIcon::ResizeHorizontal,
                        [x, y] if x == y => CursorIcon::ResizeNwSe,
                        _ => CursorIcon::ResizeNeSw,
                    },
                    Target::IconGap(axis) => {
                        if *axis == 0 {
                            CursorIcon::ResizeHorizontal
                        } else {
                            CursorIcon::ResizeVertical
                        }
                    }
                    Target::Empty => CursorIcon::Crosshair,
                };
                ui.ctx().set_cursor_icon(cursor);
            }
            if response.clicked_by(PointerButton::Primary) {
                response.surrender_focus();
                self.merge.clear();
                match target {
                    Target::Bar(d) => self.divider = bars.iter().position(|v| v.sides == d.sides),
                    Target::Window(i, _) => {
                        self.current = i;
                        self.divider = None;
                        if self.grid && self.layout.zones.len() < MAX_ZONES {
                            let before = self.layout.clone();
                            self.layout.split(i, axis, pct(pos, axis), min(axis));
                            self.record(before);
                        }
                    }
                    Target::Empty if !self.grid && (self.draw || response.double_clicked()) => {
                        let before = self.layout.clone();
                        self.add(
                            s,
                            1920. / display.scale,
                            1080. / display.scale,
                            Some([pct(pos, 0) * s.w / 100., pct(pos, 1) * s.h / 100.]),
                        );
                        self.record(before);
                    }
                    _ => {}
                }
            }
            if response.drag_started_by(PointerButton::Primary) {
                response.surrender_focus();
                let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(pos);
                let target = self.hit(r, s, origin, &bars);
                self.merge.clear();
                if let Target::Window(i, _) = target {
                    self.current = i;
                }
                if let Target::Bar(ref d) = target {
                    self.divider = bars.iter().position(|v| v.sides == d.sides);
                }
                self.drag = Some(Drag {
                    origin,
                    target,
                    before: self.layout.clone(),
                });
            }
            if let Some(drag) = &self.drag {
                let delta = (pos - drag.origin) / track.size() * 100.;
                let bounds = Rect::from_two_pos(pos, drag.origin).intersect(r);
                self.layout = drag.before.clone();
                match &drag.target {
                    Target::IconGap(axis) => {
                        if let Some(gap) = drag.before.icon_gap(s) {
                            let distance = f64::from((pos - drag.origin)[*axis] / r.size()[*axis])
                                * s.size(*axis);
                            self.layout.set_icon_gap(
                                s,
                                gap.pair,
                                gap.position + distance,
                                gap.width,
                            );
                        }
                    }
                    Target::Bar(d) => {
                        self.layout
                            .slide(d, d.at + delta[d.axis] as f64, min(d.axis))
                    }
                    Target::Window(i, sides) if !self.grid => {
                        let z = &mut self.layout.zones[*i];
                        for a in 0..2 {
                            if *sides == [0, 0] || sides[a] != 0 {
                                z.drag(a, sides[a], delta[a] as f64, min(a));
                            }
                        }
                    }
                    _ if self.grid => {
                        let b = bounds.expand(0.5).intersect(r);
                        let (x, y) = (pct(b.min, 0), pct(b.min, 1));
                        self.merge = self.layout.selection(Zone::new(
                            x,
                            y,
                            pct(b.max, 0) - x,
                            pct(b.max, 1) - y,
                        ));
                        rubber = Some(bounds);
                    }
                    _ => {
                        rubber = Some(bounds);
                        if response.drag_stopped() && bounds.width() > 5. && bounds.height() > 5. {
                            self.add(
                                s,
                                pct(bounds.max, 0) * s.w / 100. - pct(bounds.min, 0) * s.w / 100.,
                                pct(bounds.max, 1) * s.h / 100. - pct(bounds.min, 1) * s.h / 100.,
                                Some([
                                    pct(bounds.min, 0) * s.w / 100.,
                                    pct(bounds.min, 1) * s.h / 100.,
                                ]),
                            );
                        }
                    }
                }
            }
        }
        if response.drag_stopped()
            && let Some(d) = self.drag.take()
        {
            self.record(d.before);
        }
        let bars = if self.grid && self.drag.is_some() {
            self.layout.dividers()
        } else {
            bars
        };
        let n = self.layout.zones.len();
        for i in (0..n)
            .filter(|&i| i != self.current)
            .chain(std::iter::once(self.current).filter(|_| n > 0))
        {
            let frame = self.layout.zones[i].frame(s, gap);
            let b = pixel_rect(r, s, frame);
            if !b.is_positive() {
                continue;
            }
            let active = if self.grid {
                self.merge.contains(&i)
            } else {
                i == self.current
            };
            let border = if !theme.dark {
                if active {
                    theme.accent
                } else {
                    Color32::from_rgb(30, 75, 125)
                }
            } else if active {
                Color32::from_rgb(136, 233, 255)
            } else {
                Color32::from_rgb(103, 173, 244)
            };
            let fill = if !theme.dark {
                if active {
                    Color32::from_rgba_unmultiplied(119, 205, 251, 195)
                } else {
                    Color32::from_rgba_unmultiplied(184, 216, 238, 188)
                }
            } else if active {
                Color32::from_rgba_unmultiplied(24, 128, 201, 156)
            } else {
                Color32::from_rgba_unmultiplied(40, 102, 181, 125)
            };
            if self.full {
                let width = if active { 3. } else { 1.5 };
                let contrast = if theme.dark {
                    Color32::BLACK
                } else {
                    Color32::WHITE
                };
                p.rect(
                    b,
                    2,
                    fill.to_opaque().gamma_multiply(opacity),
                    Stroke::new(width + 1., contrast),
                    StrokeKind::Inside,
                );
                p.rect_stroke(b, 2, Stroke::new(width, border), StrokeKind::Inside);
            } else {
                p.rect(
                    b,
                    2,
                    fill,
                    Stroke::new(if active { 2. } else { 1. }, border),
                    StrokeKind::Inside,
                );
            }
            let ink = if theme.dark {
                Color32::WHITE
            } else {
                Color32::from_rgb(9, 39, 65)
            };
            let cp = p.with_clip_rect(b);
            let title = 23.;
            if !self.full && !self.grid && b.height() > title * 2. {
                let band = Rect::from_min_size(b.min, vec2(b.width(), title));
                cp.rect_filled(
                    band.shrink(1.),
                    2,
                    Color32::from_black_alpha(if theme.dark { 80 } else { 20 }),
                );
                for j in -1..=1 {
                    cp.circle_filled(
                        band.right_center() + vec2(-25. + j as f32 * 9., 0.),
                        2.5,
                        border,
                    );
                }
                if b.width() > 135. {
                    cp.text(
                        band.left_center() + vec2(12., 0.),
                        Align2::LEFT_CENTER,
                        format!("{} {}", tr("Window", "Fenster"), i + 1),
                        bold(13.),
                        ink,
                    );
                }
            }
            let scale = if self.physical { display.scale } else { 1. };
            let dim = physical(frame, scale);
            let details = b.width() > 145. && b.height() > 135.;
            if !self.full || self.show_tools {
                let size = (b.height().min(b.width()) * 0.23)
                    .clamp(11., if self.full { 42. } else { 34. });
                let plate = self.full.then(|| cp.add(Shape::Noop));
                let mut bounds = cp.text(
                    b.center() - vec2(0., if details { 19. } else { 0. }),
                    Align2::CENTER_CENTER,
                    (i + 1).to_string(),
                    bold(size),
                    ink,
                );
                if details {
                    bounds = bounds.union(cp.text(
                        b.center() + vec2(0., if self.full { 20. } else { 22. }),
                        Align2::CENTER_CENTER,
                        format!("{:.0} × {:.0} px", dim[2], dim[3]),
                        text(if self.full { 17. } else { 14. }),
                        ink,
                    ));
                }
                if let Some(plate) = plate
                    && b.shrink(3.).is_positive()
                {
                    cp.set(
                        plate,
                        Shape::rect_filled(
                            bounds.expand2(vec2(12., 5.)).intersect(b.shrink(3.)),
                            9,
                            theme.panel.gamma_multiply(0.94),
                        ),
                    );
                }
            }
            if active && !self.grid {
                for pos in [
                    b.left_top(),
                    b.center_top(),
                    b.right_top(),
                    b.right_center(),
                    b.right_bottom(),
                    b.center_bottom(),
                    b.left_bottom(),
                    b.left_center(),
                ] {
                    p.rect(
                        Rect::from_center_size(pos, vec2(10., 10.)),
                        2,
                        Color32::WHITE,
                        Stroke::new(1., Color32::from_gray(60)),
                        StrokeKind::Inside,
                    );
                }
            }
        }
        if self.show_tools
            && let Some(gap) = self.layout.icon_gap(s)
        {
            let column = pixel_rect(r, s, gap.frame());
            let mut size = Vec2::splat(38.);
            size[gap.pair.axis] = 7.;
            let ink = Color32::from_rgb(255, 202, 107);
            p.rect_stroke(column, 0, Stroke::new(1.5, ink), StrokeKind::Inside);
            p.rect_filled(
                Rect::from_center_size(column.center(), size.min(column.size())),
                3,
                ink,
            );
        }
        for (i, d) in bars.iter().enumerate() {
            let [a, b] = segment(grid_area(r, s, gap), d);
            let size = if d.axis == 0 {
                vec2(12., 42.)
            } else {
                vec2(42., 12.)
            };
            let active = Some(i) == self.divider;
            p.rect(
                Rect::from_center_size(a + (b - a) * 0.5, size),
                6,
                if active { theme.accent } else { Color32::WHITE },
                Stroke::new(1., Color32::from_gray(60)),
                StrokeKind::Inside,
            );
        }
        if let Some(line) = guide {
            if self.full {
                p.line_segment(line, Stroke::new(4., Color32::from_black_alpha(190)));
            }
            p.line_segment(line, Stroke::new(2., Color32::WHITE));
        }
        if let Some(b) = rubber {
            if self.full {
                p.rect_stroke(
                    b,
                    1,
                    Stroke::new(2., Color32::from_black_alpha(190)),
                    StrokeKind::Inside,
                );
            }
            p.rect(
                b,
                1,
                Color32::from_white_alpha(26),
                Stroke::new(1., Color32::WHITE),
                StrokeKind::Inside,
            );
        }
    }

    fn keyboard(&mut self, ctx: &Context, s: Screen) -> Action {
        if Popup::is_any_open(ctx) {
            return Action::Stay;
        }
        if ctx.input(|i| i.key_pressed(Key::F11)) {
            self.full = !self.full;
        }
        if crate::consume_escape(ctx) && self.drag.is_none() {
            if self.draw || !self.merge.is_empty() {
                self.draw = false;
                self.merge.clear();
                self.show_tools = true;
            } else if self.full || !self.show_tools {
                self.full = false;
                self.show_tools = true;
            } else {
                return Action::Cancel;
            }
        }
        if self.drag.is_none() && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter)) {
            // Commit pending numeric edits before the preview reads the layout.
            ctx.memory_mut(|m| m.stop_text_input());
            return Action::Apply;
        }
        if self.drag.is_none() && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S)) {
            ctx.memory_mut(|m| m.stop_text_input());
            return Action::Save;
        }
        if ctx.input(|i| i.key_pressed(Key::F2)) {
            self.show_tools = !self.show_tools;
        }
        if ctx.egui_wants_keyboard_input() || self.drag.is_some() {
            return Action::Stay;
        }
        // Use the modifiers at key-down, even if they were released before repaint.
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)) {
            self.undo(true);
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
            self.undo(false);
        }
        let old = self.layout.clone();
        let gap = self.layout.gap();
        if ctx.input(|i| i.key_pressed(Key::Delete)) {
            self.delete();
        }
        for (key, a, dir) in [
            (Key::ArrowLeft, 0, -1.),
            (Key::ArrowRight, 0, 1.),
            (Key::ArrowUp, 1, -1.),
            (Key::ArrowDown, 1, 1.),
        ] {
            if !ctx.input(|i| i.key_pressed(key)) {
                continue;
            }
            let step = if ctx.input(|i| i.modifiers.ctrl) {
                1.
            } else {
                10.
            };
            let unit = 100. / (s.size(a) - gap);
            if self.grid {
                let bars = self.layout.dividers();
                if let Some(d) = self.divider.and_then(|i| bars.get(i))
                    && a == d.axis
                {
                    self.layout
                        .slide(d, d.at + dir * step * unit, (gap + 2.) * unit);
                }
            } else if let Some(z) = self.layout.zones.get_mut(self.current) {
                z.drag(
                    a,
                    i8::from(ctx.input(|i| i.modifiers.shift)),
                    dir * step * unit,
                    (gap + 1.) * unit,
                );
            }
        }
        self.record(old);
        Action::Stay
    }

    fn navigation(&mut self, ui: &mut Ui, valid: bool) -> Action {
        let shortcut = tr("Ctrl+Enter", "Strg+Enter");
        let apply = format!("{}   ·   {shortcut}", crate::action_label());
        ui.horizontal(|ui| {
            if ui
                .button(if self.show_tools {
                    tr("Hide tools · F2", "Ausblenden · F2")
                } else {
                    tr("Tools · F2", "Werkzeuge · F2")
                })
                .clicked()
            {
                self.show_tools = !self.show_tools;
            }
            if ui
                .button(if self.full {
                    tr("Window · F11", "Fenster · F11")
                } else {
                    tr("Full screen · F11", "Vollbild · F11")
                })
                .clicked()
            {
                self.full = !self.full;
            }
            let review = ui
                .add_enabled(
                    valid,
                    Button::new(RichText::new(apply).color(Color32::WHITE))
                        .fill(Color32::from_rgb(8, 118, 57))
                        .stroke(Stroke::NONE),
                )
                .on_hover_text(tr(
                    "Review your draft before saving or applying it.",
                    "Entwurf vor dem Speichern oder Übernehmen prüfen.",
                ))
                .on_disabled_hover_text(tr(
                    "Open the tools and check the name, zone sizes and gap.",
                    "Werkzeuge öffnen und Name, Fenstergrößen und Abstand prüfen.",
                ));
            if review.clicked() {
                Action::Apply
            } else {
                Action::Stay
            }
        })
        .inner
    }

    fn icon_controls(&mut self, ui: &mut Ui, display: &Display) {
        if self.layout.zones.len() < 2 {
            return;
        }
        let s = display.screen;
        let label = |pair: crate::model::icon_gap::IconPair| {
            let orientation = if pair.axis == 0 {
                tr("vertical", "senkrecht")
            } else {
                tr("horizontal", "waagerecht")
            };
            format!(
                "{} {} {} · {orientation}",
                pair.before + 1,
                tr("and", "und"),
                pair.after + 1
            )
        };
        let none = tr("None", "Keine");
        let current = self.layout.icon_gap(s).map(|gap| gap.pair);
        let mut choice = current;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            ui.label(tr("Icon gap", "Icon-Lücke"));
            ComboBox::from_id_salt("icon_gap")
                .width(164.)
                .selected_text(choice.map(label).unwrap_or_else(|| none.to_owned()))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut choice, None, none);
                    let pairs = self.layout.without_icon_gap(s).icon_pairs(s);
                    if pairs.is_empty() {
                        ui.label(tr(
                            "Place two windows next to or above each other.",
                            "Zwei Fenster neben- oder übereinander anordnen.",
                        ));
                    }
                    for pair in pairs {
                        ui.selectable_value(&mut choice, Some(pair), label(pair));
                    }
                })
                .response
                .on_hover_text(tr(
                    "Choose two neighbouring windows. Drag the gold handle to move the gap.",
                    "Zwei benachbarte Fenster wählen. Am goldenen Griff verschiebst du die Lücke.",
                ));
            if choice != current {
                self.layout
                    .choose_icon_gap(s, choice, crate::designs::icon_width(display));
                self.grid = choice.is_none() && self.layout.is_grid();
                self.draw = false;
                self.merge.clear();
                self.divider = None;
            }
            if let Some(gap) = self.layout.icon_gap(s) {
                let scale = if self.physical { display.scale } else { 1. };
                let frame = physical(gap.frame(), scale);
                let mut start = frame[gap.pair.axis];
                let mut width = frame[gap.pair.axis + 2];
                let vertical = gap.pair.axis == 0;
                ui.label(if vertical { "X" } else { "Y" });
                let moved = number(ui, &mut start);
                ui.label(if vertical {
                    tr("Width", "Breite")
                } else {
                    tr("Height", "Höhe")
                });
                let resized = number(ui, &mut width);
                ui.label("px");
                if moved || resized {
                    let position = (start / scale).round();
                    let span = if resized {
                        ((start + width) / scale).round() - position
                    } else {
                        gap.width
                    };
                    self.layout.set_icon_gap(s, gap.pair, position, span);
                }
            }
        });
    }

    fn controls(&mut self, ui: &mut Ui, display: &Display) -> Action {
        let mut result = Action::Stay;
        let s = display.screen;
        ui.horizontal(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.layout.name)
                    .desired_width(218.)
                    .hint_text(tr("Name", "Name")),
            );
            if ui
                .add_enabled(
                    !self.history.is_empty(),
                    Button::new(tr("Undo", "Rückgängig")),
                )
                .on_hover_text(tr(
                    "Right-click on the canvas",
                    "Rechtsklick auf die Arbeitsfläche",
                ))
                .clicked()
            {
                self.undo(false);
            }
            if ui
                .add_enabled(
                    !self.redo.is_empty(),
                    Button::new(tr("Redo", "Wiederholen")),
                )
                .clicked()
            {
                self.undo(true);
            }
        });
        if self.full {
            ui.horizontal(|ui| {
                ui.label(tr("Transparency", "Transparenz"));
                ui.spacing_mut().slider_width = 170.;
                ui.spacing_mut().slider_rail_height = 6.;
                ui.visuals_mut().widgets.inactive.bg_fill = if ui.visuals().dark_mode {
                    Color32::from_rgb(77, 97, 129)
                } else {
                    Color32::from_rgb(188, 203, 220)
                };
                ui.add(
                    Slider::new(&mut self.transparency, 0..=95)
                        .suffix(" %")
                        .trailing_fill(true),
                );
                ui.separator();
                ui.label(tr("Right-click to undo", "Rückgängig per Rechtsklick"));
            });
        }
        let old = self.layout.clone();
        ui.horizontal(|ui| {
            ui.add_enabled_ui(self.layout.is_grid(), |ui| {
                if ui
                    .selectable_value(&mut self.grid, true, tr("Linked", "Gekoppelt"))
                    .clicked()
                {
                    self.draw = false;
                }
            });
            if ui
                .selectable_value(
                    &mut self.grid,
                    false,
                    tr("Free placement", "Frei platzieren"),
                )
                .clicked()
            {
                self.merge.clear();
                self.divider = None;
            }
            ui.separator();
            ui.label(tr("Gap", "Abstand"));
            let mut gap = self.layout.padding.unwrap_or(0);
            if ui
                .add(DragValue::new(&mut gap).range(0..=128).suffix(" px"))
                .changed()
            {
                self.layout.padding = Some(gap);
                if self.grid {
                    self.layout.align_edges(s);
                }
            }
        });
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.physical, true, tr("Screen px", "Bildschirm-px"));
            ui.selectable_value(&mut self.physical, false, tr("Plasma px", "Plasma-px"));
        });
        self.icon_controls(ui, display);
        let scale = if self.physical { display.scale } else { 1. };
        let gap = self.layout.gap();
        if self.grid {
            ui.label(tr(
                "Click to split  ·  Shift rotates  ·  Drag across zones to merge",
                "Klick teilt  ·  Umschalt dreht  ·  Zum Verbinden über Fenster ziehen",
            ));
            if self.merge.len() > 1 && self.drag.is_none() {
                ui.horizontal(|ui| {
                    if ui
                        .button(format!(
                            "{} {}",
                            self.merge.len(),
                            tr("zones · Merge", "Fenster verbinden")
                        ))
                        .clicked()
                    {
                        self.current = self.merge[0];
                        self.layout.merge(&self.merge);
                        self.merge.clear();
                        self.divider = None;
                    }
                    if ui
                        .button(tr("Clear selection", "Auswahl aufheben"))
                        .clicked()
                    {
                        self.merge.clear();
                    }
                });
            } else {
                let bars = self.layout.dividers();
                ui.horizontal(|ui| {
                    if !bars.is_empty() {
                        let mut idx = self.divider.unwrap_or(0).min(bars.len() - 1);
                        ui.label(tr("Divider", "Trenner"));
                        if ui
                            .add(
                                DragValue::new(&mut idx)
                                    .range(0..=bars.len() - 1)
                                    .custom_formatter(|n, _| format!("#{}", n as usize + 1)),
                            )
                            .changed()
                        {
                            self.divider = Some(idx);
                        }
                        let d = &bars[idx];
                        let unit = (s.size(d.axis) - gap) / 100.;
                        let mut value = ((d.at * unit + gap * 0.5) * scale).round();
                        ui.label(if d.axis == 0 { "X" } else { "Y" });
                        if number(ui, &mut value) {
                            self.divider = Some(idx);
                            self.layout.slide(
                                d,
                                (value / scale - gap * 0.5) / unit,
                                (gap + 2.) / unit,
                            );
                        }
                        ui.label(tr("px · Drag the white handle", "px · Weißen Griff ziehen"));
                    }
                });
            }
        } else {
            ui.horizontal(|ui| {
                let count = self.layout.zones.len();
                ui.add_enabled_ui(count < MAX_ZONES, |ui| {
                    if ui
                        .button(tr("+ Window", "+ Fenster"))
                        .on_hover_text("1920 × 1080 px")
                        .clicked()
                    {
                        self.add(s, 1920. / display.scale, 1080. / display.scale, None);
                    }
                    if ui
                        .selectable_label(self.draw, tr("Draw", "Aufziehen"))
                        .clicked()
                    {
                        self.draw = !self.draw;
                    }
                });
                if count > 0 {
                    let mut idx = self.current + 1;
                    ui.label(tr("Window", "Fenster"));
                    if ui.add(DragValue::new(&mut idx).range(1..=count)).changed() {
                        self.current = idx - 1;
                    }
                    ui.label(format!("/ {count}"));
                    if ui.button(tr("Remove", "Entfernen")).clicked() {
                        self.delete();
                    }
                }
            });
            if let Some(z) = self.layout.zones.get_mut(self.current) {
                let mut values = physical(z.frame(s, gap), scale);
                ui.horizontal(|ui| {
                    for (i, v) in values.iter_mut().enumerate() {
                        ui.label(["X", "Y", tr("W", "B"), tr("H", "H")][i]);
                        if number(ui, v) {
                            let frame = z.frame(s, gap);
                            let desired = if i < 2 {
                                (*v / scale).round()
                            } else {
                                let start = frame[i - 2];
                                (((start * scale).round() + *v) / scale).round() - start
                            };
                            z.set_pixel(i, desired, s, gap);
                        }
                    }
                });
                let [x, y, w, h] = z.frame(s, gap);
                ui.label(format!(
                    "{}   X {x}   Y {y}   ·   {w} × {h} px     ·     {}",
                    crate::units(),
                    tr("Ctrl + arrows = 1 px", "Strg + Pfeile = 1 px")
                ));
            }
            if self.draw {
                ui.label(tr(
                    "Drag to draw a new window.",
                    "Mit der Maus ein neues Fenster aufziehen.",
                ));
            }
        }
        self.record(old);
        let valid = self.layout.fits(s);
        if !valid {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                tr(
                    "Check name, zones and gap.",
                    "Name, Fenstergröße und Abstand prüfen.",
                ),
            );
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(tr("Back to gallery", "Zur Galerie")).clicked() {
                result = Action::Cancel;
            }
            if ui
                .add_enabled(
                    valid,
                    Button::new(tr(
                        "Save and return to gallery",
                        "Speichern und zur Galerie",
                    )),
                )
                .clicked()
            {
                result = Action::Save;
            }
        });
        result
    }

    fn tools(&mut self, ui: &mut Ui, display: &Display, action: &mut Action) {
        let nav = self.navigation(ui, self.layout.fits(display.screen));
        if nav != Action::Stay {
            *action = nav;
        }
        if self.show_tools {
            ui.separator();
            let a = self.controls(ui, display);
            if a != Action::Stay {
                *action = a;
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui, display: &Display, theme: Theme, blocked: bool) -> Action {
        let ctx = ui.ctx().clone();
        let mut action = if blocked {
            Action::Stay
        } else {
            self.keyboard(&ctx, display.screen)
        };
        self.canvas(ui, display, theme, blocked);
        let r = ui.max_rect();
        let title = format!(
            "{}     ·     {:.0} × {:.0}    /    {}",
            tr("Edit layout", "Layout bearbeiten"),
            display.resolution.w,
            display.resolution.h,
            display.scale_label()
        );
        Window::new(title)
            .id(Id::unique(("tools", self.full && r.width() > 1500.)))
            .resizable(false)
            .default_width(500.)
            .title_bar(self.show_tools)
            .collapsible(false)
            .pivot(Align2::CENTER_TOP)
            .default_pos(r.center_top() + vec2(0., 24.))
            .show(&ctx, |ui| {
                let material = ui.painter().add(Shape::Noop);
                self.tools(ui, display, &mut action);
                ui.painter().set(
                    material,
                    crate::look::metal(ui.painter(), ui.min_rect().expand(5.), 5),
                );
            });
        if action == Action::Apply && !self.layout.fits(display.screen) {
            self.show_tools = true;
            return Action::Stay;
        }
        if blocked { Action::Stay } else { action }
    }
}

fn number(ui: &mut Ui, v: &mut f64) -> bool {
    ui.add_sized(
        [82., 32.],
        DragValue::new(v)
            .speed(1.)
            .fixed_decimals(0)
            .range(0.0..=100_000.)
            .update_while_editing(false),
    )
    .changed()
}

#[cfg(test)]
#[test]
fn translated_fullscreen_controls_fit_the_opaque_panel() {
    use crate::language::Language;
    for language in Language::ALL {
        language.activate();
        let (ctx, app) = crate::tests::review_fixture();
        let display = &app.displays[0];
        let mut editor = Editor::new(crate::designs::with_desktop_icons(display), false, None);
        for expanded in [false, true] {
            editor.show_tools = expanded;
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(crate::look::at(0., 0., 540., 500.)),
                    ..Default::default()
                },
                |ui| {
                    editor.tools(ui, display, &mut Action::Stay);
                    assert!(
                        ui.min_rect().width() <= 540.,
                        "{language:?} {expanded} {:?}",
                        ui.min_rect()
                    );
                },
            );
            output.textures_delta.clear();
        }
    }
    Language::Auto.activate();
}

pub fn physical(frame: [f64; 4], scale: f64) -> [f64; 4] {
    let [x, y, w, h] = frame;
    let (left, top) = ((x * scale).round(), (y * scale).round());
    [
        left,
        top,
        ((x + w) * scale).round() - left,
        ((y + h) * scale).round() - top,
    ]
}
