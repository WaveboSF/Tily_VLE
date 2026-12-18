use crate::{
    App, Dialog, Source,
    designs::{FORMATS, PER_GROUP},
    editor::Editor,
    look::{at, bold, label, logo, mix, text},
    model::{Format, Layout as Plan, Zone},
    presets, storage, tr,
};
use eframe::egui::*;

impl App {
    fn card(&mut self, ui: &mut Ui, r: Rect, id: Source, detail: &str) {
        let t = self.theme;
        let item = self.plan(id);
        let selected = self.selected == id;
        let resp = ui
            .interact(r, ui.make_persistent_id(format!("{id:?}")), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let hot = resp.hovered() || resp.has_focus();
        let fill = if selected {
            mix(t.panel, t.accent, 0.12)
        } else if hot {
            mix(t.panel, t.accent, 0.065)
        } else {
            t.panel
        };
        let edge = if selected || hot { t.accent } else { t.edge };
        let p = ui.painter();
        t.raised(p, r, fill, edge, 9);
        if selected {
            p.rect_stroke(r, 9, Stroke::new(2., edge), StrokeKind::Inside);
        }
        let mut image = r.shrink(12.);
        image.max.y = r.bottom() - if detail.is_empty() { 36. } else { 54. };
        t.preview(
            p,
            image,
            item,
            self.displays[self.monitor].screen,
            false,
            selected || hot,
        );
        let name = if item.name.chars().count() > ((r.width() - 20.) / 8.) as usize {
            format!(
                "{}…",
                item.name
                    .chars()
                    .take(((r.width() - 30.) / 8.) as usize)
                    .collect::<String>()
            )
        } else {
            item.name.clone()
        };
        let ink = if selected { t.accent } else { t.ink };
        if detail.is_empty() {
            p.text(
                r.center_bottom() - vec2(0., 21.),
                Align2::CENTER_CENTER,
                name,
                bold(13.),
                ink,
            );
        } else {
            label(p, r.left_bottom() + vec2(14., -36.), &name, bold(14.), ink);
            label(
                p,
                r.left_bottom() + vec2(14., -16.),
                detail,
                text(12.5),
                t.muted,
            );
        }
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &item.name));
        let resp = resp.on_hover_text(&item.name);
        if resp.clicked() {
            self.selected = id;
            self.status.clear();
        }
        if resp.double_clicked() {
            self.selected = id;
            self.edit();
        }
    }

    fn import(&mut self) -> Result<(), String> {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(tr("Layout JSON", "Layout JSON"), &["json"])
            .pick_file()
        {
            let mut list = self.saved.clone();
            let mut first = None;
            for l in storage::import(&path)? {
                let idx = list.iter().position(|e| e == &l).unwrap_or_else(|| {
                    list.push(l);
                    list.len() - 1
                });
                first.get_or_insert(idx);
            }
            storage::store(&mut self.saved, list)?;
            self.selected = Source::Saved(first.unwrap());
            self.status = tr("Imported locally.", "Lokal importiert.").into();
        }
        Ok(())
    }

    fn refresh(&mut self) -> Result<(), String> {
        let screens = crate::platform::displays();
        if !screens.is_empty() {
            self.displays = screens;
            self.choose_monitor(0);
        }
        self.check_kzones();
        let saved = storage::library()?;
        self.saved = saved;
        self.selected = if self.live.is_empty() {
            Source::Preset(2)
        } else {
            Source::Live(0)
        };
        self.status.clear();
        Ok(())
    }

    fn shell(&self, ui: &Ui, page: &str) -> Rect {
        let t = self.theme;
        let p = ui.painter().clone();
        let r = ui.max_rect();
        p.rect_filled(r, 0, t.bg);
        let w = (r.width() - 60.).min(1240.);
        let x = r.center().x - w / 2.;
        let y = r.top();
        let footer = r.bottom() - 78.;
        p.rect_filled(at(r.left(), y, r.width(), 75.), 0, mix(t.bg, t.panel, 0.62));
        p.add(crate::look::metal(&p, at(r.left(), y, r.width(), 75.), 0));
        p.hline(r.x_range(), y + 75., Stroke::new(1., t.edge));
        logo(&p, at(x, y + 21., 32., 32.), t.accent);
        label(&p, pos2(x + 46., y + 37.), "Tily_VLE", bold(25.), t.ink);
        label(&p, pos2(x + 172., y + 38.), page, text(18.), t.muted);
        p.hline(r.x_range(), footer, Stroke::new(1., t.edge));
        at(x, y + 76., w, footer - y - 77.)
    }

    pub fn gallery(&mut self, ui: &mut Ui) -> Result<(), String> {
        let t = self.theme;
        let page = if ui.max_rect().width() < 1010. {
            tr("Layout Editor", "Layout-Editor")
        } else {
            tr("Visual Layout Editor", "Visueller Layout-Editor")
        };
        let body = self.shell(ui, page);
        let x = body.left();
        let end = body.right();
        let y = ui.max_rect().top();
        if t.button(
            ui,
            at(end - 500., y + 20., 138., 35.),
            tr("Settings", "Einstellungen"),
            false,
        )
        .clicked()
        {
            self.dialog = Some(Dialog::Settings);
        }
        if t.button(
            ui,
            at(end - 352., y + 20., 116., 35.),
            tr("Import…", "Importieren…"),
            false,
        )
        .clicked()
        {
            self.import()?;
        }
        if t.button(
            ui,
            at(end - 226., y + 20., 116., 35.),
            tr("Export…", "Exportieren…"),
            false,
        )
        .clicked()
        {
            self.dialog = Some(Dialog::Export(Format::KZones, true));
        }
        if t.button(
            ui,
            at(end - 100., y + 20., 100., 35.),
            tr("About", "Über"),
            false,
        )
        .clicked()
        {
            self.dialog = Some(Dialog::About);
        }
        let mut section = ui.new_child(UiBuilder::new().max_rect(body));
        section.set_clip_rect(body);
        let result = ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(&mut section, |ui| self.contents(ui));
        result.inner?;
        let fy = body.bottom() + 20.;
        if t.button(
            ui,
            at(x, fy, 165., 40.),
            tr("+  New layout", "+  Neues Layout"),
            false,
        )
        .clicked()
        {
            self.dialog = Some(Dialog::Create(
                format!("{} {}", tr("Layout", "Layout"), self.saved.len() + 1),
                false,
            ));
        }
        if let Source::Saved(i) = self.selected
            && t.button(
                ui,
                at(x + 175., fy, 102., 40.),
                tr("Delete", "Löschen"),
                false,
            )
            .clicked()
        {
            self.dialog = Some(Dialog::Remove(i));
        }
        let left = if matches!(self.selected, Source::Saved(_)) {
            x + 290.
        } else {
            x + 180.
        };
        let msg = at(left, fy, end - left - 423., 40.);
        if !self.status.is_empty() {
            let resp = ui.place(
                msg,
                Label::new(RichText::new(&self.status).color(t.muted).size(13.)).truncate(),
            );
            resp.on_hover_text(&self.status);
        }
        if t.button(
            ui,
            at(end - 407., fy, 179., 40.),
            tr("Edit in window", "Im Fenster bearbeiten"),
            false,
        )
        .clicked()
        {
            self.edit();
            self.editor.as_mut().unwrap().full = false;
        }
        if t.button(
            ui,
            at(end - 216., fy, 216., 40.),
            crate::action_label(),
            true,
        )
        .on_hover_text(tr(
            "Review the selected layout before applying it.",
            "Das gewählte Layout vor dem Übernehmen prüfen.",
        ))
        .clicked()
        {
            self.apply()?;
        }
        Ok(())
    }

    pub fn review_layout(&mut self, ui: &mut Ui) -> Result<(), String> {
        let t = self.theme;
        let body = self.shell(ui, tr("Apply layout", "Layout übernehmen"));
        let p = ui.painter().clone();
        let w = body.width();
        let panel = at(
            body.left(),
            body.top() + 20.,
            w,
            (body.height() * 0.32).clamp(154., 225.),
        );
        t.raised(&p, panel, t.panel, t.edge, 12);
        let inner = panel.shrink(18.);
        let plan = self.pending_layout();
        let display = &self.displays[self.monitor];
        let image = at(
            inner.left(),
            inner.top(),
            inner.width() * 0.55,
            inner.height(),
        );
        t.preview(&p, image, plan, display.screen, true, true);
        let left = image.right() + 24.;
        let mid = panel.center().y;
        for (dy, value, font, color) in [
            (-41., display.name.as_str(), bold(16.), t.accent),
            (0., plan.name.as_str(), bold(26.), t.ink),
        ] {
            let r = at(left, mid + dy - 18., inner.right() - left, 36.);
            ui.place(
                r,
                Label::new(RichText::new(value).font(font).color(color))
                    .truncate()
                    .halign(Align::LEFT),
            )
            .on_hover_text(value);
        }
        p.text(
            pos2((left + inner.right()) / 2., mid + 42.),
            Align2::CENTER_CENTER,
            layout_summary(plan, display),
            text(17.),
            t.muted,
        );
        let card = Rect::from_min_max(
            pos2(body.left(), panel.bottom() + 16.),
            body.right_bottom() - vec2(0., 18.),
        );
        t.raised(&p, card, t.panel, t.edge, 12);
        if self.busy() {
            label(
                &p,
                card.left_top() + vec2(20., 40.),
                tr("Applying layout…", "Layout wird übernommen…"),
                text(17.),
                t.ink,
            );
            self.reviewing = true;
            return Ok(());
        }
        let content = card.shrink(20.);
        let mut section = ui.new_child(UiBuilder::new().id_salt("review").max_rect(content));
        section.set_clip_rect(content);
        let style = section.style_mut();
        style.text_styles.insert(TextStyle::Body, text(17.));
        style.text_styles.insert(TextStyle::Button, text(17.));
        style.text_styles.insert(TextStyle::Heading, bold(21.));
        style.spacing.item_spacing = vec2(14., 14.);
        style.spacing.button_padding = vec2(16., 9.);
        style.spacing.interact_size.y = 40.;
        let escape = self.dialog.is_none()
            && !Popup::is_any_open(ui.ctx())
            && crate::consume_escape(ui.ctx());
        let ready = ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(&mut section, |ui| -> Result<bool, String> {
                ui.set_width(ui.available_width() - 12.);
                self.kzones_options(ui)
            })
            .inner?;
        let y = body.bottom() + 18.;
        let right = body.right();
        let ok = at(right - 152., y, 152., 44.);
        if self.editor.is_some() {
            label(
                &p,
                pos2(body.left(), y + 22.),
                tr(
                    "OK also saves this edit locally.",
                    "OK speichert den Entwurf auch lokal.",
                ),
                text(16.),
                t.muted,
            );
        }
        let destination = if self.editor.is_some() {
            tr("Back to editor", "Zurück zum Editor")
        } else {
            tr("Back to gallery", "Zurück zur Galerie")
        };
        let back = t
            .button(ui, at(right - 377., y, 212., 44.), destination, false)
            .on_hover_text(tr(
                "Go back without applying · Esc",
                "Zurück ohne Übernehmen · Esc",
            ));
        if escape || back.clicked() {
            ui.ctx().request_repaint();
            return Ok(());
        }
        let mut confirm = ui.new_child(UiBuilder::new().max_rect(ok));
        if !ready {
            confirm.disable();
        }
        if t.button(&mut confirm, ok, "OK", true).clicked() && ready {
            self.start_transfer(ui.ctx())?;
            ui.ctx().request_repaint();
        }
        self.reviewing = true;
        Ok(())
    }

    fn contents(&mut self, ui: &mut Ui) -> Result<(), String> {
        let t = self.theme;
        let w = ui.available_width() - 12.;
        let p = ui.painter().clone();
        let (r, _) = ui.allocate_exact_size(vec2(w, 72.), Sense::hover());
        let x = r.left();
        let y = r.top();
        let end = x + w;
        let screen = &self.displays[self.monitor];
        let s = screen.screen;
        let dpi = screen
            .dpi
            .map_or(String::new(), |v| format!("    ·    {v:.0} dpi"));
        let icon = at(x + 1., y + 24., 39., 23.);
        p.rect_stroke(icon, 3, Stroke::new(1.7, t.accent), StrokeKind::Inside);
        p.hline(x + 13.0..=x + 28., y + 51., Stroke::new(2., t.accent));
        p.text(
            icon.center(),
            Align2::CENTER_CENTER,
            (self.monitor + 1).to_string(),
            bold(12.),
            t.accent,
        );
        let info = format!(
            "{}    ·    {:.0} × {:.0}    ·    {}{}    ·    {}  {:.0} × {:.0}",
            screen.name,
            screen.resolution.w,
            screen.resolution.h,
            screen.scale_label(),
            dpi,
            crate::units(),
            s.w,
            s.h
        );
        label(&p, pos2(x + 54., y + 36.), &info, text(14.), t.ink);
        if self.displays.len() > 1
            && t.button(
                ui,
                at(end - 260., y + 19., 135., 34.),
                tr("Next display", "Monitor wechseln"),
                false,
            )
            .clicked()
        {
            self.choose_monitor((self.monitor + 1) % self.displays.len());
        }
        if t.button(
            ui,
            at(end - 114., y + 19., 114., 34.),
            tr("Reload", "Neu laden"),
            false,
        )
        .clicked()
        {
            self.refresh()?;
        }
        let (panel, _) = ui.allocate_exact_size(vec2(w, 201.), Sense::hover());
        t.raised(&p, panel, t.panel, t.edge, 12);
        let b = panel.shrink(18.);
        let mut image = b;
        image.max.x = b.left() + (b.width() * 0.61).min(615.);
        let plan = self.plan(self.selected);
        t.preview(
            &p,
            image,
            plan,
            self.displays[self.monitor].screen,
            true,
            true,
        );
        let ix = image.right() + 29.;
        let iy = panel.center().y;
        let role = match self.selected {
            Source::Live(0) => tr("KZones  ·  Default layout", "KZones  ·  Standardlayout"),
            Source::Live(_) => "KZones",
            Source::Imported(_) => tr("Import  ·  JSON", "Import  ·  JSON"),
            Source::Saved(_) => tr("My layouts", "Eigene Layouts"),
            Source::Preset(_) | Source::Design(_) => tr("Template", "Vorlage"),
        };
        label(&p, pos2(ix, iy - 61.), role, bold(13.), t.accent);
        let name_box = at(ix, iy - 47., b.right() - ix, 39.);
        label(
            &p.with_clip_rect(name_box.intersect(p.clip_rect())),
            name_box.left_center(),
            &plan.name,
            bold(20.),
            t.ink,
        );
        ui.interact(name_box, Id::unique("plan-name"), Sense::hover())
            .on_hover_text(&plan.name);
        let summary = layout_summary(plan, &self.displays[self.monitor]);
        label(&p, pos2(ix, iy + 8.), &summary, text(14.), t.muted);
        if t.button(
            ui,
            at(ix, iy + 36., 203., 35.),
            tr("Edit in full screen", "Im Vollbild bearbeiten"),
            false,
        )
        .clicked()
        {
            self.edit();
        }
        let (h, _) = ui.allocate_exact_size(vec2(w, 44.), Sense::hover());
        label(
            &p,
            h.left_center(),
            tr("Templates", "Vorlagen"),
            bold(18.),
            t.ink,
        );
        let screen = self.displays[self.monitor].screen;
        let mut tabs = ui.new_child(
            UiBuilder::new()
                .max_rect(at(x + 105., h.top(), w - 378., h.height()))
                .layout(Layout::left_to_right(Align::Center)),
        );
        tabs.spacing_mut().item_spacing.x = 4.;
        tabs.selectable_value(&mut self.group, None, tr("Basics", "Grundformen"));
        for (i, (wide, high)) in FORMATS.into_iter().enumerate() {
            let (a, b) = if screen.w < screen.h {
                (high, wide)
            } else {
                (wide, high)
            };
            tabs.selectable_value(&mut self.group, Some(i), format!("{a}:{b}"));
        }
        if let Some(group) = self.group {
            let first = group * PER_GROUP;
            let count = if group + 1 == FORMATS.len() {
                self.designs.len() - first
            } else {
                PER_GROUP
            };
            p.text(
                h.right_center(),
                Align2::RIGHT_CENTER,
                if count > PER_GROUP {
                    tr(
                        "5 designs  ·  Optional icon gap",
                        "5 Designs  ·  Optionale Icon-Lücke",
                    )
                } else {
                    tr("4 designs  ·  0–4 px gap", "4 Designs  ·  0–4 px Abstand")
                },
                text(14.),
                t.muted,
            );
            let (row, _) = ui.allocate_exact_size(vec2(w, 100.), Sense::hover());
            let cw = (w - 12. * (count - 1) as f32) / count as f32;
            for i in 0..count {
                self.card(
                    ui,
                    at(x + i as f32 * (cw + 12.), row.top(), cw, row.height()),
                    Source::Design(first + i),
                    "",
                );
            }
        } else {
            label(
                &p,
                h.right_center() - vec2(258., 0.),
                tr("Window count", "Anzahl der Fenster"),
                text(14.),
                t.muted,
            );
            for (off, symbol, delta) in [(116., "−", -1), (32., "+", 1)] {
                if t.button(
                    ui,
                    at(end - off, h.center().y - 15., 32., 30.),
                    symbol,
                    false,
                )
                .clicked()
                {
                    self.count = (self.count as i32 + delta).clamp(2, 12) as usize;
                    self.presets = presets(self.count, screen);
                }
            }
            p.text(
                h.right_center() - vec2(58., 0.),
                Align2::CENTER_CENTER,
                self.count.to_string(),
                bold(15.),
                t.ink,
            );
            let (row, _) = ui.allocate_exact_size(vec2(w, 100.), Sense::hover());
            let cw = (w - 60.) / 6.;
            for i in 0..6 {
                self.card(
                    ui,
                    at(x + i as f32 * (cw + 12.), row.top(), cw, row.height()),
                    Source::Preset(i),
                    "",
                );
            }
        }
        let (h, _) = ui.allocate_exact_size(vec2(w, 38.), Sense::hover());
        label(
            &p,
            h.left_center(),
            tr("Custom layouts", "Eigene Layouts"),
            bold(18.),
            t.ink,
        );
        let cards = (0..self.live.len())
            .map(Source::Live)
            .chain((0..self.imported.len()).map(Source::Imported))
            .chain((0..self.saved.len()).map(Source::Saved))
            .collect::<Vec<_>>();
        let cw = (w - 36.) / 4.;
        for chunk in cards.chunks(4) {
            let (row, _) = ui.allocate_exact_size(vec2(w, 131.), Sense::hover());
            for (i, &id) in chunk.iter().enumerate() {
                let source = match id {
                    Source::Imported(_) => tr("Import", "Import"),
                    Source::Live(_) => "KZones",
                    _ => tr("Local", "Lokal"),
                };
                let detail = format!(
                    "{}   ·   {} {}",
                    source,
                    self.plan(id).zones.len(),
                    if self.plan(id).zones.len() == 1 {
                        tr("window", "Fenster")
                    } else {
                        tr("windows", "Fenster")
                    }
                );
                self.card(
                    ui,
                    at(x + i as f32 * (cw + 12.), row.top(), cw, row.height()),
                    id,
                    &detail,
                );
            }
        }
        ui.add_space(12.);
        Ok(())
    }

    pub fn popup(&mut self, ctx: &Context) -> Result<(), String> {
        let Some(mut dialog) = self.dialog.take() else {
            return Ok(());
        };
        let response =
            Modal::new(Id::unique("popup")).show(ctx, |ui| self.dialog_content(ui, &mut dialog));
        let dismiss = response.should_close();
        if !response.inner? && !dismiss {
            self.dialog = Some(dialog);
        }
        Ok(())
    }

    fn dialog_content(&mut self, ui: &mut Ui, dialog: &mut Dialog) -> Result<bool, String> {
        let ctx = ui.ctx().clone();
        let mut close = false;
        let mut error = None;
        ui.set_width(490.);
        ui.add_space(6.);
        match dialog {
            Dialog::Settings => {
                use crate::language::Language;
                let material = ui.painter().add(Shape::Noop);
                ui.heading(tr("Settings", "Einstellungen"));
                ui.add_space(12.);
                let mut choice = Language::preference();
                ui.horizontal(|ui| {
                    ui.label(tr("Language", "Sprache"));
                    ComboBox::from_id_salt("language")
                        .width(245.)
                        .selected_text(choice.label())
                        .show_ui(ui, |ui| {
                            for lang in Language::ALL {
                                ui.selectable_value(&mut choice, lang, lang.label());
                            }
                        });
                });
                if choice != Language::preference() {
                    storage::save_language(&storage::preferences(), choice)?;
                    choice.activate();
                    if !self.displays.is_empty() {
                        let group = self.group;
                        self.choose_monitor(self.monitor);
                        self.group = group;
                    }
                    self.status.clear();
                    ctx.request_repaint();
                }
                ui.add_space(16.);
                close = ui.button(tr("Close", "Schließen")).clicked();
                ui.painter().set(
                    material,
                    crate::look::metal(ui.painter(), ui.min_rect().expand(5.), 5),
                );
            }
            Dialog::Export(format, geometry) => {
                ui.heading(tr("Export layout", "Layout exportieren"));
                ui.label(&self.plan(self.selected).name);
                ui.horizontal(|ui| {
                    ui.selectable_value(format, Format::KZones, "KZones");
                    ui.selectable_value(format, Format::Magnetile, "Magnetile");
                    ui.selectable_value(format, Format::PlasmaZones, "PlasmaZones");
                });
                ui.label(match format {
                    Format::KZones => tr(
                        "KWin Scripts / KZones / Layouts",
                        "KWin-Skripte / KZones / Layouts",
                    ),
                    Format::Magnetile => tr(
                        "KWin Scripts / Magnetile / Layouts",
                        "KWin-Skripte / Magnetile / Layouts",
                    ),
                    Format::PlasmaZones => tr(
                        "Use the KZones import in PlasmaZones.",
                        "In PlasmaZones den KZones-Import verwenden.",
                    ),
                });
                ui.checkbox(
                    geometry,
                    tr(
                        "Only name, gap and geometry",
                        "Nur Name, Abstand und Geometrie",
                    ),
                );
                if !*geometry {
                    ui.label(tr(
                        "Additional data may include application names.",
                        "Zusatzdaten können Anwendungsnamen enthalten.",
                    ));
                }
                let items = [self.plan(self.selected).for_export(*format, *geometry)];
                ui.horizontal(|ui| {
                    close = ui.button(tr("Cancel", "Abbrechen")).clicked();
                    if ui.button(tr("Copy JSON", "JSON kopieren")).clicked() {
                        ctx.copy_text(serde_json::to_string_pretty(&items).expect("finite layout"));
                        self.status = tr("JSON copied.", "JSON kopiert.").into();
                        close = true;
                    }
                    if ui.button(tr("Save file…", "Datei speichern…")).clicked()
                        && let Some(path) = rfd::FileDialog::new()
                            .add_filter("JSON", &["json"])
                            .set_file_name("tily-layout.json")
                            .save_file()
                    {
                        if let Err(e) = storage::export(&path, &items) {
                            error = Some(e);
                        } else {
                            self.status = tr("Layout exported.", "Layout exportiert.").into();
                        }
                        close = true;
                    }
                });
            }
            Dialog::About => {
                ui.heading(format!("Tily_VLE   {}", env!("CARGO_PKG_VERSION")));
                ui.label(
                    RichText::new(tr(
                        "Visual Layout Editor   ·   Rust   ·   MIT",
                        "Visueller Layout-Editor   ·   Rust   ·   MIT",
                    ))
                    .color(self.theme.accent),
                );
                ui.label(
                    RichText::new(tr(
                        "Built by S.F. WaveboSF and OpenAI Codex",
                        "Entwickelt von S.F. WaveboSF und OpenAI Codex",
                    ))
                    .strong(),
                );
                ui.label("© 2026 S.F. WaveboSF");
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!(
                        "{}  ·  Linux, Windows 11, macOS",
                        tr("Downloads", "Downloads")
                    ));
                    let url = "https://github.com/WaveboSF/Tily_VLE/releases/latest";
                    if ui
                        .button(tr("Copy link", "Link kopieren"))
                        .on_hover_text(url)
                        .clicked()
                    {
                        ctx.copy_text(url.to_owned());
                    }
                });
                ui.separator();
                ui.label(
                    RichText::new(tr("Special thanks", "Unser Dank")).color(self.theme.accent),
                );
                ui.label(tr(
                    "Thank you to the Magnetile team for the original Visual Layout Editor and to gerritdevriese and the KZones team for window tiling in KDE Plasma.",
                    "Vielen Dank an das Magnetile-Team für den ursprünglichen Visual Layout Editor und an gerritdevriese und das KZones-Team für das Fenster-Tiling in KDE Plasma.",
                ));
                ui.label(tr(
                    "Thanks to the TextureCraft team for inspiring our brushed metal finish and to the Rust team for the language and tools.",
                    "Danke an das TextureCraft-Team für die Inspiration zur gebürsteten Metalloberfläche und an das Rust-Team für die Sprache und die Werkzeuge.",
                ));
                ui.small(tr(
                    "Magnetile and KZones retain their GPL-3.0 licenses.",
                    "Für Magnetile und KZones gilt weiterhin die GPL-3.0.",
                ));
                ui.small("github.com/jcearnal/magnetile   ·   github.com/gerritdevriese/kzones");
                ui.collapsing(tr("MIT license", "MIT-Lizenz"), |ui| {
                    ScrollArea::vertical()
                        .max_height((ctx.content_rect().height() - 535.).clamp(65., 240.))
                        .show(ui, |ui| {
                            ui.small(include_str!("../LICENSE"));
                        });
                });
                close = ui.button(tr("Close", "Schließen")).clicked();
            }
            Dialog::Error(e) => {
                ui.heading(tr(
                    "Could not complete the operation",
                    "Vorgang fehlgeschlagen",
                ));
                ui.label(e.as_str());
                close = ui.button("OK").clicked();
            }
            Dialog::Create(name, grid) => {
                ui.heading(tr("New layout", "Neues Layout"));
                ui.add(TextEdit::singleline(name).desired_width(470.));
                ui.horizontal(|ui| {
                    for (is_grid, title, desc) in [
                        (
                            true,
                            tr("Linked", "Gekoppelt"),
                            tr(
                                "Split, merge, move dividers",
                                "Teilen, verbinden, Trenner ziehen",
                            ),
                        ),
                        (
                            false,
                            tr("Free placement", "Frei platzieren"),
                            tr(
                                "Place and resize windows",
                                "Fenster frei setzen und skalieren",
                            ),
                        ),
                    ] {
                        ui.vertical(|ui| {
                            let (r, resp) =
                                ui.allocate_exact_size(vec2(238., 121.), Sense::click());
                            let t = self.theme;
                            let fill = if *grid == is_grid {
                                mix(t.panel, t.accent, 0.18)
                            } else {
                                t.bg
                            };
                            t.raised(
                                ui.painter(),
                                r,
                                fill,
                                if *grid == is_grid { t.accent } else { t.edge },
                                8,
                            );
                            t.preview(
                                ui.painter(),
                                at(r.left() + 18., r.top() + 10., 202., 56.),
                                &self.presets[if is_grid { 2 } else { 1 }],
                                self.displays[self.monitor].screen,
                                false,
                                *grid == is_grid,
                            );
                            label(
                                ui.painter(),
                                r.left_bottom() + vec2(12., -37.),
                                title,
                                bold(15.),
                                t.ink,
                            );
                            label(
                                ui.painter(),
                                r.left_bottom() + vec2(12., -16.),
                                desc,
                                text(12.),
                                t.muted,
                            );
                            if resp.clicked() {
                                *grid = is_grid;
                            }
                        });
                    }
                });
                ui.horizontal(|ui| {
                    close = ui.button(tr("Cancel", "Abbrechen")).clicked();
                    if ui
                        .add_enabled(
                            !name.trim().is_empty(),
                            Button::new(tr("Create layout", "Layout erstellen")),
                        )
                        .clicked()
                    {
                        let d = &self.displays[self.monitor];
                        let mut layout = if *grid {
                            self.presets[2].clone()
                        } else {
                            let w = (1920. / d.scale / d.screen.w * 100.).min(100.);
                            let h = (1080. / d.scale / d.screen.h * 100.).min(100.);
                            Plan::new(name, 0, vec![Zone::new(50. - w / 2., 50. - h / 2., w, h)])
                        };
                        layout.name = name.trim().into();
                        self.editor = Some(Editor::new(layout, *grid, None));
                        close = true;
                    }
                });
            }
            Dialog::Remove(index) => {
                ui.heading(tr("Delete local layout?", "Lokales Layout löschen?"));
                ui.label(&self.saved[*index].name);
                ui.horizontal(|ui| {
                    close = ui.button(tr("Cancel", "Abbrechen")).clicked();
                    if ui.button(tr("Delete", "Löschen")).clicked() {
                        let mut next = self.saved.clone();
                        next.remove(*index);
                        if let Err(e) = storage::store(&mut self.saved, next) {
                            error = Some(e);
                        } else {
                            self.selected = Source::Preset(2);
                        }
                        close = true;
                    }
                });
            }
            Dialog::Discard(quit) => {
                ui.heading(tr("Discard changes?", "Änderungen verwerfen?"));
                ui.horizontal(|ui| {
                    close = ui.button(tr("Keep editing", "Weiter bearbeiten")).clicked();
                    if ui.button(tr("Discard", "Verwerfen")).clicked() {
                        close = true;
                        self.editor = None;
                        if *quit {
                            self.quit(&ctx);
                        }
                    }
                });
            }
        }
        if let Some(err) = error {
            return Err(err);
        }
        Ok(close)
    }
}

fn layout_summary(plan: &Plan, display: &crate::storage::Display) -> String {
    if let Some(gap) = plan.icon_gap(display.screen) {
        return format!(
            "{} {}  ·  {} {}–{}  ·  {:.0} px",
            plan.zones.len(),
            tr("windows", "Fenster"),
            tr("Icon gap", "Icon-Lücke"),
            gap.pair.before + 1,
            gap.pair.after + 1,
            crate::editor::physical(gap.frame(), display.scale)[gap.pair.axis + 2]
        );
    }
    format!(
        "{} {}    ·    {} {} px",
        plan.zones.len(),
        if plan.zones.len() == 1 {
            tr("window", "Fenster")
        } else {
            tr("windows", "Fenster")
        },
        tr("Gap", "Abstand"),
        plan.gap()
    )
}
