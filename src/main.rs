mod designs;
mod editor;
mod gallery;
mod look;
mod model;
mod plasma;
#[cfg(test)]
mod tests;

use editor::{Action, Editor};
use eframe::egui::{self, Context, ViewportCommand};
use model::Layout;
use plasma::Display;
use std::{
    sync::{
        OnceLock,
        mpsc::{self, Receiver},
    },
    time::{Duration, Instant},
};

fn prefers_german<'a>(locales: impl IntoIterator<Item = &'a str>) -> bool {
    for value in locales {
        for locale in value.split(':') {
            let code = locale
                .trim()
                .split(['_', '-', '.', '@'])
                .next()
                .unwrap_or_default();
            if code.eq_ignore_ascii_case("de") {
                return true;
            }
            if code.eq_ignore_ascii_case("en") {
                return false;
            }
            if !code.is_empty() && code != "C" && code != "POSIX" && !value.contains(':') {
                return false;
            }
        }
        if value.contains(':') {
            return false;
        }
    }
    false
}

fn german() -> bool {
    static GERMAN: OnceLock<bool> = OnceLock::new();
    *GERMAN.get_or_init(|| {
        let locale =
            std::fs::read_to_string(look::config().join("plasma-localerc")).unwrap_or_default();
        let setting = |key| {
            locale
                .lines()
                .find_map(|line| line.strip_prefix(key))
                .unwrap_or("")
        };
        let env = |key| std::env::var(key).unwrap_or_default();
        prefers_german([
            env("LANGUAGE").as_str(),
            env("LC_ALL").as_str(),
            env("LC_MESSAGES").as_str(),
            setting("LANGUAGE="),
            env("LANG").as_str(),
            setting("LANG="),
        ])
    })
}

fn tr(en: &'static str, de: &'static str) -> &'static str {
    if german() { de } else { en }
}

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
    Export(model::Format, bool),
    Create(String, bool),
    Remove(usize),
    Discard(bool),
    Error(String),
}
struct Transfer {
    job: Receiver<Result<(), String>>,
    next: Vec<Layout>,
}

struct App {
    theme: look::Theme,
    displays: Vec<Display>,
    monitor: usize,
    live: Vec<Layout>,
    saved: Vec<Layout>,
    imported: Vec<Layout>,
    presets: Vec<Layout>,
    designs: Vec<Layout>,
    group: Option<usize>,
    count: usize,
    selected: Source,
    editor: Option<Editor>,
    dialog: Option<Dialog>,
    status: String,
    transfer: Option<Transfer>,
    updated: Instant,
    fullscreen: bool,
    allow_close: bool,
}

fn presets(count: usize, screen: model::Screen) -> Vec<Layout> {
    let mut list = model::templates(count);
    let names = [
        "Solo",
        "Staffel",
        "Nebeneinander",
        "Übereinander",
        "Mosaik",
        "Breite Mitte",
    ];
    for (l, name) in list.iter_mut().zip(names) {
        l.align_edges(screen);
        if german() {
            l.name = name.into();
        }
    }
    list
}

impl App {
    fn new(ctx: &Context) -> Self {
        look::fonts(ctx);
        let theme = look::Theme::read(ctx);
        theme.setup(ctx);
        let displays = plasma::displays();
        let mut status = String::new();
        let live = plasma::read().unwrap_or_else(|e| {
            status = e;
            vec![]
        });
        let saved = plasma::library().unwrap_or_else(|e| {
            status = e;
            vec![]
        });
        let path = plasma::state().join("templates.json");
        let mut imported = if path.exists() {
            plasma::import(&path).unwrap_or_else(|e| {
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
            saved,
            imported,
            presets: vec![],
            count: 3,
            selected,
            editor: None,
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
        let Some(editor) = &self.editor else {
            return Ok(());
        };
        let plan = editor.layout.clone();
        if !plan.fits(self.displays[self.monitor].screen) {
            return Err(tr("Check name and gap.", "Name und Abstand prüfen.").into());
        }
        let mut list = self.saved.clone();
        let idx = if let Some(i) = editor.replace {
            list[i] = plan;
            i
        } else if let Some(i) = list.iter().position(|l| l == &plan) {
            i
        } else {
            list.push(plan);
            list.len() - 1
        };
        plasma::store(&mut self.saved, list)?;
        self.selected = Source::Saved(idx);
        self.status = tr("Saved locally.", "Lokal gespeichert.").into();
        self.editor = None;
        Ok(())
    }

    fn apply(&mut self, ctx: &Context) -> Result<(), String> {
        if self.transfer.is_some() {
            return Ok(());
        }
        let plan = self.plan(self.selected);
        if !plan.fits(self.displays[self.monitor].screen) {
            return Err(tr(
                "Check zone size and spacing.",
                "Fenstergröße und Abstand prüfen.",
            )
            .into());
        }
        if self.live.is_empty() {
            return Err(tr(
                "KZones configuration unavailable. Enable KZones and reload.",
                "Keine KZones-Konfiguration verfügbar. KZones aktivieren und neu laden.",
            )
            .into());
        }
        let expected = self.live.clone();
        let next = plasma::activate(&expected, plan);
        let data = next.clone();
        let (tx, job) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(plasma::apply(&expected, &data));
            ctx.request_repaint();
        });
        self.transfer = Some(Transfer { job, next });
        Ok(())
    }

    fn progress(&mut self, ctx: &Context) {
        let Some(t) = self.transfer.take() else {
            return;
        };
        match t.job.try_recv() {
            Ok(Ok(())) => {
                self.live = t.next;
                self.selected = Source::Live(0);
                self.status = tr(
                    "Saved to Plasma and reloaded KZones.",
                    "In Plasma gespeichert und KZones neu geladen.",
                )
                .into();
            }
            Ok(Err(e)) => self.dialog = Some(Dialog::Error(e)),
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
                egui::Modal::new(egui::Id::unique("working")).show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(tr("Applying layout…", "Layout wird übernommen…"));
                    });
                });
            }
        }
    }

    fn choose_monitor(&mut self, index: usize) {
        self.monitor = index;
        let s = self.displays[index].screen;
        self.group = Some(designs::nearest(s));
        self.designs = designs::compact(s);
        self.presets = presets(self.count, s);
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
            if self.transfer.is_some() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            } else if self.editor.as_ref().is_some_and(|e| e.layout != e.original) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.dialog = Some(Dialog::Discard(true));
            }
        }
        if let Some(editor) = self.editor.as_mut() {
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
                Action::Apply => {
                    self.save()?;
                    self.apply(&ctx)?;
                }
            }
        } else {
            self.gallery(ui)?;
        }
        self.popup(&ctx)?;
        self.progress(&ctx);
        let full = self.editor.as_ref().is_some_and(|e| e.full);
        if self.fullscreen != full {
            self.fullscreen = full;
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(full));
        }
        Ok(())
    }
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        if let Err(e) = self.update(ui) {
            self.dialog = Some(Dialog::Error(e));
            ui.ctx().request_repaint();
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
