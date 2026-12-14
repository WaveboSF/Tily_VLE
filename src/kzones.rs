use crate::{App, Source, model::Layout, plasma, tr};
use eframe::egui::Ui;
use std::process::Command;

#[derive(Debug, PartialEq)]
pub enum Setup {
    Missing,
    Inactive,
    First,
    Error(String),
}

pub fn inspect() -> (Vec<Layout>, Option<Setup>) {
    let layouts = plasma::read();
    let state = match plasma::running() {
        Ok(false) => Some(if installed() { Setup::Inactive } else { Setup::Missing }),
        Err(_) => Some(Setup::Error(tr(
            "KWin is unavailable. Use a KDE Plasma session with busctl and the KDE configuration tools.",
            "KWin ist nicht erreichbar. Für die Übernahme brauchst du KDE Plasma, busctl und die KDE-Konfigurationswerkzeuge.",
        ).into())),
        Ok(true) => match &layouts {
            Ok(list) if list.is_empty() => Some(Setup::First),
            Ok(_) => None,
            Err(e) => Some(Setup::Error(e.clone())),
        },
    };
    (layouts.unwrap_or_default(), state)
}

fn installed() -> bool {
    use std::{env, path::PathBuf};
    let home = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    let dirs = env::var_os("XDG_DATA_DIRS")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    home.into_iter()
        .chain(env::split_paths(&dirs))
        .any(|d| d.is_absolute() && d.join("kwin/scripts/kzones/metadata.json").is_file())
}

fn settings() -> Result<(), String> {
    let mut child = Command::new("kcmshell6")
        .arg("kcm_kwin_scripts")
        .spawn()
        .or_else(|_| {
            Command::new("systemsettings")
                .arg("kcm_kwin_scripts")
                .spawn()
        })
        .map_err(|_| {
            tr(
                "Open System Settings › Window Management › KWin Scripts.",
                "Öffne Systemeinstellungen › Fensterverwaltung › KWin-Skripte.",
            )
            .to_string()
        })?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

impl App {
    pub fn check_kzones(&mut self) {
        (self.live, self.setup) = inspect();
        if matches!(self.selected, Source::Live(_)) {
            self.selected = if self.live.is_empty() {
                Source::Preset(2)
            } else {
                Source::Live(0)
            };
        }
    }

    pub fn kzones_options(&mut self, ui: &mut Ui) -> Result<bool, String> {
        let ready = matches!(self.setup, None | Some(Setup::First));
        match self.setup.as_ref() {
            None => {
                ui.label(tr(
                    "OK backs up the current list, sets the KZones default and quits Tily_VLE. Open windows stay in place.",
                    "OK sichert die Liste, setzt den KZones-Standard und beendet Tily_VLE. Offene Fenster bleiben an ihrem Platz.",
                ));
            }
            Some(Setup::First) => {
                ui.label(tr(
                    "OK saves your first layout in KZones, reloads the script and quits Tily_VLE.",
                    "OK speichert dein erstes Layout in KZones, lädt das Skript neu und beendet Tily_VLE.",
                ));
            }
            Some(Setup::Missing) => {
                ui.label(tr(
                    "KZones is a separate KWin script. In KWin Scripts, choose Get New…, search for KZones and install it. Enable KZones and click Apply.",
                    "KZones ist ein separates KWin-Skript. Wähle unter KWin-Skripte „Neue holen…“, suche nach KZones und installiere es. Aktiviere KZones und klicke auf „Anwenden“.",
                ));
            }
            Some(Setup::Inactive) => {
                ui.label(tr(
                    "KZones is installed. Enable it under KWin Scripts and click Apply.",
                    "KZones ist installiert. Aktiviere es unter KWin-Skripte und klicke auf „Anwenden“.",
                ));
            }
            Some(Setup::Error(e)) => {
                ui.label(tr(
                    "Could not verify KZones. No settings were changed.",
                    "KZones konnte nicht geprüft werden. Deine Einstellungen bleiben unverändert.",
                ));
                ui.label(e);
            }
        }
        if ready {
            eframe::egui::CollapsingHeader::new(tr("When do zones appear?", "Wann erscheinen die Felder?"))
                .default_open(ui.available_height() > 225.)
                .show(ui, |ui| {
                ui.label(tr(
                    "In KWin Scripts, open the settings for KZones.",
                    "Öffne unter KWin-Skripte die Einstellungen für KZones.",
                ));
                ui.label(tr(
                    "To show zones while dragging, turn on “Enable Zone Overlay” and select “I start moving a window” under “Show overlay when”.",
                    "Für Felder direkt beim Ziehen aktiviere „Enable Zone Overlay“ und wähle unter „Show overlay when“ die Option „I start moving a window“.",
                ));
                ui.label(tr(
                    "“Enable Zone Selector” shows a separate layout picker at the top edge. Both options can be on.",
                    "„Enable Zone Selector“ zeigt die Layoutauswahl am oberen Rand. Beide Optionen lassen sich kombinieren.",
                ));
                if ui.button(tr("Open KWin Scripts", "KWin-Skripte öffnen")).clicked() {
                    return settings();
                }
                Ok::<(), String>(())
            }).body_returned.transpose()?;
        } else {
            ui.label(tr(
                "You can still edit, save and export layouts.",
                "Bearbeiten, Speichern und Exportieren geht auch ohne KZones.",
            ));
        }
        if !ready {
            ui.horizontal(|ui| -> Result<(), String> {
                if ui
                    .button(tr("Open KWin Scripts", "KWin-Skripte öffnen"))
                    .clicked()
                {
                    settings()?;
                }
                if ui.button(tr("Check again", "Erneut prüfen")).clicked() {
                    self.check_kzones();
                    ui.ctx().request_repaint();
                }
                Ok(())
            })
            .inner?;
        }
        Ok(ready)
    }
}
