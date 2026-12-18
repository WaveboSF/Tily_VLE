mod storage;
use plasma as platform;
mod designs;
mod editor;
mod gallery;
mod kzones;
mod language;
mod look;
mod model;
#[cfg(test)]
mod placement;
mod plasma;
#[cfg(test)]
mod tests;

use editor::{Action, Editor};
use eframe::egui::{self, Context, ViewportCommand};
use language::tr;
use model::Layout;
use std::{
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};
use storage::Display;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Source {
    Live(usize),
    Saved(usize),
    Imported(usize),
    Preset(usize),
    Design(usize),
}

enum Dialog {
    About,
    Settings,
    Export(model::Format, bool),
    Create(String, bool),
    Remove(usize),
    Discard(bool),
    Error(String),
}

struct App {
    theme: look::Theme,
    displays: Vec<Display>,
    monitor: usize,
    live: Vec<Layout>,
    setup: Option<kzones::Setup>,
    saved: Vec<Layout>,
    imported: Vec<Layout>,
    presets: Vec<Layout>,
    designs: Vec<Layout>,
    group: Option<usize>,
    count: usize,
    selected: Source,
    editor: Option<Editor>,
    reviewing: bool,
    dialog: Option<Dialog>,
    status: String,
    transfer: Option<Receiver<Result<(), String>>>,
    updated: Instant,
    fullscreen: bool,
    allow_close: bool,
}

fn presets(count: usize, screen: model::Screen) -> Vec<Layout> {
    let mut list = model::templates(count);
    let names = [
        tr("Solo", "Solo"),
        tr("Cascade", "Staffel"),
        tr("Side by side", "Nebeneinander"),
        tr("Stacked", "Übereinander"),
        tr("Mosaic", "Mosaik"),
        tr("Wide center", "Breite Mitte"),
    ];
    for (l, name) in list.iter_mut().zip(names) {
        l.align_edges(screen);
        l.name = name.into();
    }
    list
}

impl App {
    fn new(ctx: &Context) -> Self {
        let preference = storage::load_language(&storage::preferences());
        if let Ok(choice) = &preference {
            choice.activate();
        }
        look::fonts(ctx);
        let theme = look::Theme::read(ctx);
        theme.setup(ctx);
        let displays = crate::platform::displays();
        let mut status = preference.err().unwrap_or_default();
        let (live, setup) = kzones::inspect();
        let saved = storage::library().unwrap_or_else(|e| {
            status = e;
            vec![]
        });
        let path = storage::state().join("templates.json");
        let mut imported = if path.exists() {
            storage::import(&path).unwrap_or_else(|e| {
                status = e;
                vec![]
            })
        } else {
            vec![]
        };
        for (i, l) in imported.iter_mut().enumerate() {
            if ["Benutzerdefiniertes Layout ", "Custom Layout "]
                .iter()
                .any(|prefix| {
                    l.name
                        .strip_prefix(prefix)
                        .is_some_and(|s| s.parse::<usize>().is_ok())
                })
            {
                l.name = format!("Panorama {}", i + 1);
            }
        }
        let selected = if live.is_empty() {
            Source::Preset(2)
        } else {
            Source::Live(0)
        };
        let mut app = Self {
            theme,
            designs: vec![],
            group: None,
            displays,
            monitor: 0,
            live,
            setup,
            saved,
            imported,
            presets: vec![],
            count: 3,
            selected,
            editor: None,
            reviewing: false,
            dialog: None,
            status,
            transfer: None,
            updated: Instant::now(),
            fullscreen: false,
            allow_close: false,
        };
        if !app.displays.is_empty() {
            app.choose_monitor(0);
        }
        app
    }

    fn plan(&self, id: Source) -> &Layout {
        match id {
            Source::Live(i) => &self.live[i],
            Source::Saved(i) => &self.saved[i],
            Source::Imported(i) => &self.imported[i],
            Source::Preset(i) => &self.presets[i],
            Source::Design(i) => &self.designs[i],
        }
    }

    fn edit(&mut self) {
        let l = self.plan(self.selected).clone();
        let grid = l.is_grid() && self.selected != Source::Preset(0);
        let replace = if let Source::Saved(i) = self.selected {
            Some(i)
        } else {
            None
        };
        self.editor = Some(Editor::new(l, grid, replace));
    }

    fn save(&mut self) -> Result<(), String> {
        if self.editor.is_none() {
            return Ok(());
        }
        self.save_pending_layout()
    }

    fn save_pending_layout(&mut self) -> Result<(), String> {
        let plan = self.pending_layout().clone();
        if !plan.fits(self.displays[self.monitor].screen) {
            return Err(tr("Check name and gap.", "Name und Abstand prüfen.").into());
        }
        let mut list = self.saved.clone();
        let idx = if let Some(i) = self.editor.as_ref().and_then(|e| e.replace) {
            list[i] = plan;
            i
        } else if let Some(i) = list.iter().position(|l| l == &plan) {
            i
        } else {
            list.push(plan);
            list.len() - 1
        };
        storage::store(&mut self.saved, list)?;
        self.selected = Source::Saved(idx);
        self.status = tr("Saved locally.", "Lokal gespeichert.").into();
        self.editor = None;
        Ok(())
    }

    fn pending_layout(&self) -> &Layout {
        self.editor
            .as_ref()
            .map(|editor| &editor.layout)
            .unwrap_or_else(|| self.plan(self.selected))
    }

    fn apply(&mut self) -> Result<(), String> {
        if self.busy() || self.reviewing {
            return Ok(());
        }
        if self.setup.is_some() {
            self.check_kzones();
        }
        let plan = self.pending_layout();
        let display = &self.displays[self.monitor];
        if !plan.fits(display.screen) {
            return Err(tr(
                "Check zone size and spacing.",
                "Fenstergröße und Abstand prüfen.",
            )
            .into());
        }
        self.reviewing = true;
        Ok(())
    }

    fn quit(&mut self, ctx: &Context) {
        self.allow_close = true;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    fn busy(&self) -> bool {
        self.transfer.is_some()
    }

    fn start_transfer(&mut self, ctx: &Context) -> Result<(), String> {
        if self.transfer.is_some() {
            return Ok(());
        }
        self.save()?;
        let plan = self.plan(self.selected);
        let expected = self.live.clone();
        let data = plasma::activate(&expected, plan);
        let (tx, job) = mpsc::channel();
        let ctx = ctx.clone();
        let language = language::Language::preference();
        std::thread::spawn(move || {
            language.activate();
            let _ = tx.send(plasma::apply(&expected, &data));
            ctx.request_repaint();
        });
        self.transfer = Some(job);
        Ok(())
    }

    fn progress(&mut self, ctx: &Context) {
        let Some(t) = self.transfer.take() else {
            return;
        };
        match t.try_recv() {
            Ok(Ok(())) => self.quit(ctx),
            Ok(Err(e)) => {
                self.check_kzones();
                self.dialog = Some(Dialog::Error(e));
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.dialog = Some(Dialog::Error(
                    tr(
                        "KZones transfer interrupted",
                        "Übernahme in KZones unterbrochen",
                    )
                    .into(),
                ))
            }
            Err(mpsc::TryRecvError::Empty) => {
                self.transfer = Some(t);
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }
    }

    fn choose_monitor(&mut self, index: usize) {
        self.monitor = index;
        let s = self.displays[index].screen;
        self.group = Some(designs::nearest(s));
        self.designs = designs::compact(s);
        self.designs.insert(
            designs::ICON_INDEX,
            designs::with_desktop_icons(&self.displays[index]),
        );
        self.presets = presets(self.count, s);
    }

    fn editor_fullscreen(&self) -> bool {
        self.editor.as_ref().is_some_and(|editor| editor.full)
    }

    fn fallback(&mut self, ctx: &Context) {
        if self.displays.is_empty() {
            let scale = ctx.native_pixels_per_point().unwrap_or(1.);
            let size = ctx
                .input(|i| i.viewport().monitor_size)
                .unwrap_or_else(|| ctx.content_rect().size())
                * ctx.zoom_factor();
            self.displays.push(Display {
                name: tr("Display", "Bildschirm").into(),
                scale: scale.into(),
                resolution: model::Screen {
                    w: (size.x * scale).round() as f64,
                    h: (size.y * scale).round() as f64,
                },
                dpi: None,
                screen: model::Screen {
                    w: size.x.round() as f64,
                    h: size.y.round() as f64,
                },
            });
        }
    }

    fn update(&mut self, ui: &mut egui::Ui) -> Result<(), String> {
        let ctx = ui.ctx().clone();
        let first = self.displays.is_empty();
        self.fallback(&ctx);
        if first {
            self.choose_monitor(0);
        }
        let interval = Duration::from_secs(2);
        ctx.request_repaint_after(interval);
        if self.updated.elapsed() >= interval {
            self.updated = Instant::now();
            let theme = look::Theme::read(&ctx);
            if theme != self.theme {
                self.theme = theme;
                theme.setup(&ctx);
            }
        }
        if !self.allow_close && ctx.input(|i| i.viewport().close_requested()) {
            if self.busy() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            } else if self.editor.as_ref().is_some_and(|e| e.layout != e.original) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.dialog = Some(Dialog::Discard(true));
            }
        }
        if self.busy() {
            self.progress(&ctx);
            if !self.busy() {
                self.reviewing = false;
            }
        }
        if self.allow_close {
            return Ok(());
        }
        if std::mem::take(&mut self.reviewing) {
            self.review_layout(ui)?;
        } else if let Some(editor) = self.editor.as_mut() {
            match editor.show(
                ui,
                &self.displays[self.monitor],
                self.theme,
                self.dialog.is_some(),
            ) {
                Action::Stay => {}
                Action::Cancel if editor.layout != editor.original => {
                    self.dialog = Some(Dialog::Discard(false))
                }
                Action::Cancel => self.editor = None,
                Action::Save => self.save()?,
                Action::Apply => self.apply()?,
            }
        } else {
            self.gallery(ui)?;
        }
        if self.allow_close {
            return Ok(());
        }
        self.popup(&ctx)
    }
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if let Err(e) = self.update(ui) {
            self.dialog = Some(Dialog::Error(e));
            ui.ctx().request_repaint();
        }
        let full = self.editor_fullscreen();
        if self.fullscreen != full {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Fullscreen(full));
            self.fullscreen = full;
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("tily-vle")
            .with_icon(look::icon())
            .with_inner_size([1120., 815.])
            .with_min_inner_size([910., 620.])
            .with_transparent(true),
        ..Default::default()
    };
    eframe::run_native(
        "Tily_VLE",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    )
}

fn action_label() -> &'static str {
    tr("Apply layout…", "Layout übernehmen…")
}

// Holding Esc must not go through multiple views or open a discard dialog.
fn consume_escape(ctx: &Context) -> bool {
    ctx.input_mut(|input| {
        let fresh = input.events.iter().any(|e| {
            matches!(
                e,
                egui::Event::Key {
                    key: egui::Key::Escape,
                    pressed: true,
                    repeat: false,
                    ..
                }
            )
        });
        input.consume_key(egui::Modifiers::NONE, egui::Key::Escape) && fresh
    })
}

fn units() -> &'static str {
    "Plasma"
}
