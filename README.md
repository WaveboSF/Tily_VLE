# <img src="icons/tily-vle-256.png" width="64" height="64" alt="Toucan and squirrel"> Tily_VLE

Tily_VLE is a native Rust window layout editor for Linux, Windows 11 and macOS.
Place windows over your desktop in a transparent full-screen editor or work in
a scaled preview with the same aspect ratio as your display.

The editor follows your system theme and language. Open **Settings** to choose
**Deutsch**, **English**, **Français** or **Español**. Choose **Automatic** to
follow the system again. The fallback language is English.

![Tily_VLE with four equal windows in the Mosaic template on a sample 1920 × 1080 display](docs/four-corners.png)

## Downloads

**[Tily_VLE 1.1.1](https://github.com/WaveboSF/Tily_VLE/releases/tag/v1.1.1) · Updated 19 December 2026**

The Mac installer and app-only ZIP now include [drag targets](#drag-a-window-on-macos).
Both macOS and [Windows 11](#drag-a-window-on-windows-11) can show a small map
of your saved layout as you move a window. **Download fresh checksums** with
the Mac packages. The Linux and Windows files are unchanged in this update.

> [!IMPORTANT]
> **macOS window control is optional.** You can edit, save and export layouts
> without it. On macOS 27.3 or later, use **Choose Apps** to limit control
> to the apps you want to move. A new ad hoc signature may require fresh
> approval even when the version stays at 1.1.1.
>
> **[Mac setup in English](#macos-window-access) · [Mac-Anleitung auf Deutsch](#macos-auf-deutsch)**

| Platform | Installer | Manual installation |
| --- | --- | --- |
| Linux x86-64 · KDE Plasma | [**Linux setup (.run)**](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-Setup-amd64.run) · [SHA-256](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-Setup-amd64.run.sha256) | [Portable TAR.GZ](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-linux-x86_64.tar.gz) |
| Windows 11 x64 | [**Windows setup (.exe)**](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-Setup-x64.exe) · [SHA-256](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-Setup-x64.exe.sha256) | [Portable ZIP](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-Windows11-x64.zip) |
| macOS · Apple silicon and Intel | [**Universal setup (.zip)**](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-macOS-universal-Setup.zip) · [SHA-256](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-macOS-universal-Setup.zip.sha256) | [App only (.zip)](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-macOS-universal.zip) |

Each installer has its own **SHA-256** link above. [SHA256SUMS](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/SHA256SUMS)
covers the three manual downloads and the Linux source archive.

**[Linux source for this build (TAR.GZ)](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-linux-source.tar.gz)** · [Build on Linux](#build-from-source-on-linux)

This repository contains the Linux editor and installer under the MIT license.
The Windows and macOS apps and their installers are distributed as binaries only.
Tily_VLE is independent of the operating system vendors.

### Install or update

[Check your download](#check-your-download) before opening it. Quit Tily_VLE
before updating. The installers run under your account and keep your layouts.

- **Linux** — In Dolphin, open **Properties → Permissions** for the `.run`
  file, allow execution, then double-click it and choose **Install** or **Update**.
- **Windows 11** — If the quick menu is running, choose **Quit Tily_VLE**
  from the notification area. Run the setup EXE. It adds Tily_VLE to the
  Start menu and offers a desktop shortcut. Leave **Hide the Windows Snap Bar
  at the top** unchecked to keep your current settings. Select it to hide the
  layout picker that appears when you drag a window to the top edge.
  Other snap gestures stay available. To remove Tily_VLE, open
  **Settings → Apps → Installed apps**. If setup hid the bar and it is still
  hidden, the uninstaller offers to restore your previous setting.

  **Still seeing the Snap Bar?** Save your work and restart Windows.
  Signing out and back in may also work. Windows can keep the previous
  setting for the current session. Even with the bar hidden, dragging to
  the top edge can still maximize the window.

- **macOS** — If Tily_VLE is running, choose **Quit Tily_VLE** in the menu bar.
  Extract the setup ZIP, open **Tily_VLE Setup** and choose
  **Install / Update**. The app goes into your personal Applications folder.
  Select the alias option to add a desktop shortcut. To remove the app,
  open the same setup again and choose **Uninstall**.

For a manual installation, extract the archive and run `./tily-vle` on Linux
or `tily-vle.exe` on Windows. On macOS, move `Tily_VLE.app` to Applications.

The Windows app and installer are unsigned. The app requires the Visual C++
v14 x64 runtime (`VCRUNTIME140.dll`). The Mac app and installer use ad hoc
signatures and have no Developer ID signature or notarization. Windows or
macOS may warn or block startup. Keep your system protections enabled.

## Apply a layout

Choose **Apply layout…** in the gallery or editor. While editing you can also
press **Ctrl+Enter** (**Cmd+Enter** on macOS), even when the tools are hidden.
Review the selected display and layout in the main window. **Esc** returns to
the previous view without applying changes. **OK** saves the layout and closes
the editor after a successful transfer or move. If anything fails, the editor
stays open and explains the problem.

KDE keeps the applied KZones configuration. On Windows and macOS, the
editor reopens with the last layout you saved or confirmed. **Reload** keeps
your current selection if the layout is still available. You choose the
windows each time you apply a layout. Tily_VLE never replays moves at login.

> [!IMPORTANT]
> **Zone Overlay and Zone Selector are available only on Linux with KDE Plasma and KZones.**
> Windows 11 has its own Tily_VLE drag targets when background mode is on.
> On macOS, enable window control and close the editor to use Tily_VLE drag targets.

| Platform | While dragging a window | What **Apply layout…** does |
| --- | --- | --- |
| Linux · KDE Plasma | KZones can show targets immediately, at the top edge, or both. | Sets the KZones layout. Drag each window to its target. |
| Windows 11 | [Drop on a Tily_VLE thumbnail](#drag-a-window-on-windows-11) with the editor closed. Windows Snap is separate. | Assign open windows to numbered positions and confirm to move them. |
| macOS | [Drop on a Tily_VLE map](#drag-a-window-on-macos) while the menu bar icon is active and the editor is closed. | Assign open windows and confirm. Moving them requires [window access](#macos-window-access). |

### First use on KDE Plasma

You can design, save and export layouts without KZones. To apply a layout
directly, you need the separate [KZones KWin script](https://github.com/gerritdevriese/kzones#installation).

1. Choose a layout in Tily_VLE and click **Apply layout…**.
2. If KZones is missing or disabled, click **Open KWin Scripts**. Use **Get New…** to install KZones if needed. Enable it, click **Apply**, then return to Tily_VLE and click **Check again**.
3. Review the preview and click **OK**. Tily_VLE saves the layout and reloads KZones.

### Linux only · Zone Overlay and Zone Selector

![The same three-zone layout in two modes. One large zone is on the left and two smaller zones are stacked on the right. The pointer targets the upper right zone on the desktop or in the top-edge selector.](docs/kzones-drag.png)

Tily_VLE defines the layout. [KZones](https://github.com/gerritdevriese/kzones)
controls what appears when you drag a window. The same layout can feel
different on two computers because each desktop has its own KZones settings.

In **System Settings → Window Management → KWin Scripts**, open the settings
for **KZones**. In KZones 0.9.2 these options work independently.

- **Show the fields immediately.** Turn on **Enable Zone Overlay**. Under
  **Show overlay when**, select **I start moving a window**. Start dragging
  by the title bar and drop on the highlighted target. If the shortcut
  option is selected instead, dragging alone will not reveal the overlay.
- **Pick a layout at the top edge.** Turn on **Enable Zone Selector**.
  Drag the window to the top of the screen and choose a field in a thumbnail.
  With the overlay off, this selector can still appear.

Click **Apply** in KDE. Both options can be enabled together. Applying a layout
in Tily_VLE leaves these preferences unchanged.

### Assign windows on Windows 11 and macOS

Choose individual windows or use **Auto-assign** to fill numbered positions
in list order. Review your choices before pressing **OK**. You can go back
to the editor and fine-tune the layout. Changing the number of zones clears
the assignments. Window titles and assignments stay in memory only.

Leave all positions empty and click **Save only** to keep a draft and return
to the gallery. For a saved layout opened from the gallery, **Done** closes
the editor. Both actions leave other windows in place.

Restore minimized or maximized windows first. The editor uses the work area
available around the taskbar or Dock. Applications may enforce minimum sizes.
If a move fails, **Restore positions** can undo moves already made.

### Drag a window on macOS

1. [Allow window control](#macos-window-access) for the app you want to move.
2. In Tily_VLE, turn on **Settings → Show layout targets when dragging windows**.
   This option starts off. Save or confirm a layout, then close the editor.
   The Tily_VLE icon stays in the menu bar.
3. Drag a resizable window by its title bar. Each target shows a map of the
   whole layout. Move the pointer onto a map and release when the intended
   area lights up. To move freely, release between maps or hold **Control**.

Opening the editor pauses the targets. **Quit Tily_VLE** stops them. Launch
Tily_VLE again after signing in. Enabling drag targets adds no login item.
If you see only the usual edge tiling, check the permission for that specific
app and make sure the editor is closed.

### macOS window access

**Just editing layouts?** You can create, save and export them without
granting window control. To try moving windows, start with one app and
a blank document. You can add other apps later. Tily_VLE does not need
Full Disk Access.

#### Choose individual apps on macOS 27.3 or later

1. Open a normal, resizable window in the app you want to move, for example
   TextEdit. Launch the installed **Tily_VLE.app** from Applications.
2. In Tily_VLE, choose **Settings → Allow window control…** and select
   **TextEdit**. A checkmark means macOS currently allows access to that app.
3. **No prompt?** Click **Open Privacy & Security…** in Tily_VLE.
   In System Settings, look for **Privacy & Security → System & App Protection Override**.
   The name of this pane can sound alarming. It also lets you grant access
   to just one app.
4. Click **+** and choose **Tily_VLE**. Check the recent requests at the
   bottom of the menu. If necessary, browse to the installed app in your
   personal Applications folder. Leave the installer out of this list.
5. Click **Choose Apps**, add **TextEdit** and confirm. These are two
   different selections. **Tily_VLE** is the controller. **TextEdit** is
   the app it may control.
6. Choose **Ask First** to confirm requests or **At Any Time** for ongoing
   access to that app. Click **Done**. If prompted, authenticate in macOS.
   Return to Tily_VLE and [try the drag steps](#drag-a-window-on-macos).

Window control can allow actions beyond moving and resizing windows in each
selected app. Grant access only to apps you trust Tily_VLE to control.
[Apple explains the scope of these permissions](https://support.apple.com/en-us/149699).

| What you see | What to do |
| --- | --- |
| Tily_VLE already lists individual apps | Click the info button next to Tily_VLE. Use **+** inside its details to add the missing app. Check its permission and click **Done**. |
| Tily_VLE can control the entire Mac | To narrow the grant, remove access for Tily_VLE only. Add it again with **+** and choose **Choose Apps**. |
| The window snaps at an edge, but there are no maps | Edge tiling can come from macOS. Check the permission for that app, enable drag targets, save the layout and close the editor. Look for the menu bar icon. |
| Targets work in one app but not another | Check the second app’s permission. Try a standard window outside full screen. Some apps impose minimum sizes. |
| Access stopped working after an update | A locally signed build may require approval again. Quit Tily_VLE from its menu, check the installed copy and renew only its entry if necessary. |

#### Earlier macOS versions

In Tily_VLE, choose **Settings → Allow window control…**. If needed, enable
the installed app under **System Settings → Privacy & Security → Accessibility**
or **System Preferences → Security & Privacy → Privacy → Accessibility**.
The available options depend on the macOS version.

### macOS auf Deutsch

**Zum Entwerfen, Speichern und Exportieren brauchst du keine Freigabe.**
Probiere die Fenstersteuerung zuerst mit einem leeren Dokument in einer
einzigen App aus. Festplattenvollzugriff ist dafür nicht nötig.

**Einzelne Apps ab macOS 27.3 freigeben**

1. Öffne beispielsweise TextEdit mit einem leeren Dokument. Starte die
   installierte **Tily_VLE.app** aus deinem persönlichen Programme-Ordner.
2. Wähle in Tily_VLE **Einstellungen → Fensterzugriff erlauben…** und
   klicke auf **TextEdit**. Ein Häkchen zeigt an, dass macOS den Zugriff
   derzeit erlaubt.
3. **Keine Rückfrage?** Klicke in Tily_VLE auf **Datenschutz & Sicherheit öffnen…**.
   In den Systemeinstellungen findest du unter **Datenschutz & Sicherheit**
   den Punkt **Umgehen von Schutzfunktionen für System und Apps**. Trotz
   des Namens kannst du hier gezielt einzelne Apps freigeben.
4. Klicke auf **+**. Wähle **Tily_VLE** aus den letzten Anfragen unten im
   Menü oder aus dem Programme-Ordner. Wähle die installierte App,
   keinesfalls das Installationsprogramm.
5. Klicke auf **Apps auswählen** und füge **TextEdit** hinzu. Du wählst
   also zweimal aus. **Tily_VLE** soll die Fenster steuern. **TextEdit**
   ist die App, deren Fenster bewegt werden dürfen.
6. Wähle **Zuerst fragen** für eine Rückfrage oder **Immer** bzw. **Jederzeit**
   für dauerhaften Zugriff auf diese App. Klicke auf **Fertig**. Bestätige
   die Änderung bei Bedarf direkt in macOS.

Die Freigabe kann auch andere Aktionen in der ausgewählten App erlauben.
Beschränke sie auf die Apps, die du mit Tily_VLE steuern möchtest.
[Apple erklärt den Umfang der Freigaben](https://support.apple.com/de-de/149699).

**Das erste Fenster einrasten lassen**

1. Aktiviere in Tily_VLE **Einstellungen → Layoutfelder beim Ziehen von Fenstern anzeigen**.
   Speichere oder bestätige dein Layout und schließe das Editorfenster.
   Das Tily_VLE-Symbol bleibt in der Menüleiste.
2. Ziehe das TextEdit-Fenster an der Titelleiste. Die kleinen Vorschauen
   zeigen jeweils das ganze Layout. Ziehe den Mauszeiger auf eine Vorschau.
   Sobald das große Zielfeld aufleuchtet, lass die Maustaste los.
3. Zum freien Verschieben halte **Ctrl** gedrückt oder lass zwischen den
   Vorschauen los. Das Öffnen des Editors pausiert die Ziehfelder.
   **Tily_VLE beenden** stoppt sie. Starte Tily_VLE nach der Anmeldung
   erneut, wenn du die Ziehfelder verwenden möchtest.

**Wenn etwas fehlt**

- **Eine weitere App freigeben** geht über das **ⓘ** neben Tily_VLE.
  Mit dem **+** im Detailfenster ergänzt du die App. Prüfe ihre Freigabe
  und klicke auf **Fertig**.
- **Vollzugriff einschränken** geht über **Zugriff entfernen** beim Eintrag
  von Tily_VLE. Füge Tily_VLE danach über **+** erneut hinzu und wähle
  **Apps auswählen**.
- **Nur die Bildschirmkante reagiert?** Das kann die Fensteraufteilung von
  macOS sein. Prüfe die Freigabe für die jeweilige App, das Menüleistensymbol
  und die Einstellung für die Ziehfelder. Verwende ein normales Fenster
  außerhalb des Vollbilds. Manche Apps haben eine Mindestgröße.
- **Nach einem Update** kann macOS trotz gleicher Versionsnummer erneut
  nachfragen. Beende Tily_VLE über das Menü und erneuere bei Bedarf nur
  den Eintrag der installierten App.
- **Auf älteren macOS-Versionen** findest du die Freigabe unter
  **Datenschutz & Sicherheit → Bedienungshilfen** oder unter
  **Sicherheit → Datenschutz → Bedienungshilfen**.

### Drag a window on Windows 11

1. Open **Settings** and enable **Keep running in the background**. It starts off.
2. Save or confirm your layout and close the editor. Look for the Tily_VLE icon
   near the clock. You can leave **Start when I sign in to Windows** off.
3. Drag a restored, resizable window by its title bar. Each target shows a
   small map of the whole layout with its own position in cyan.
4. Move the pointer onto a map. When the full-size target lights up,
   release the mouse button to place the window.

To move freely, release between the maps or hold **Ctrl** during the drag.
The targets appear without going to the top edge. Hiding the Windows Snap
Bar is optional. **Quit Tily_VLE** stops the targets as well as the quick menu.

### Windows quick menu and preferences

Left-click the Tily_VLE icon in the notification area to open the editor.
Right-click for **Edit layout**, **Apply layout**, **Saved layouts**,
**Settings** and **Quit Tily_VLE**. The icon may be under the arrow next to
the clock. Selecting a saved layout opens its preview. Confirm the window
assignments before anything moves. Opening Tily_VLE again brings the existing
session forward.

You can also reach the same menu from **Settings → Show quick menu** in
the gallery. Changes apply immediately to the current Windows account.

- **Language** follows the Windows display language by default. Choose Deutsch,
  English, Français or Español to override it, or Automatic to follow Windows
  again. Saved layout names are preserved.
- **Keep running in the background** keeps the quick menu and drag targets active after
  closing the window, **Done** or successful placement. **Quit Tily_VLE**
  ends the process without changing that preference.
- **Start when I sign in to Windows** registers this copy of the executable for
  the current user. With background mode enabled only the icon appears.
  Otherwise the gallery opens. Disable automatic startup before moving the EXE.

Both switches start off and are independent. If the notification icon cannot
be created, Tily_VLE opens visibly and closing the window ends the process.

## Check your download

Save the package and its checksum file in the same folder and run the matching
command there. Stop if the check fails. Verify the macOS ZIP before extracting it.

### Installers

Use the **SHA-256** link beside your installer in the [download table](#downloads).

**Windows 11 setup (PowerShell)**

```powershell
$file = 'Tily_VLE-1.1.1-Setup-x64.exe'
$actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $file -ErrorAction Stop).Hash.ToLowerInvariant()
$expected = Get-Content -LiteralPath "$file.sha256" -Raw -ErrorAction Stop
if ($expected.Trim() -eq "$actual  $file") { 'Checksum OK' } else { throw 'Checksum mismatch' }
```

**macOS setup**

```sh
shasum -a 256 -c Tily_VLE-1.1.1-macOS-universal-Setup.zip.sha256
```

**Linux setup**

```sh
sha256sum --check Tily_VLE-1.1.1-Setup-amd64.run.sha256
```

### Manual downloads and Linux source

Download [SHA256SUMS](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/SHA256SUMS)
for these four archives.

**Linux binary or source archive**

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

**Windows 11 portable ZIP (PowerShell)**

```powershell
$file = 'Tily_VLE-1.1.1-Windows11-x64.zip'
$actual = (Get-FileHash -Algorithm SHA256 $file).Hash.ToLowerInvariant()
if (-not ((Get-Content SHA256SUMS) -contains "$actual  $file")) { throw 'Checksum mismatch' }
```

**macOS app-only ZIP**

```sh
grep -F '  Tily_VLE-1.1.1-macOS-universal.zip' SHA256SUMS | shasum -a 256 -c -
```

## Run on Linux

The Linux binary targets glibc 2.31 or newer and requires a graphical
session with Wayland or X11 and OpenGL.

The graphical installer runs offline under your account. It checks the bundled
archive, installs the editor in `~/.local/bin` and adds an application menu
entry. The desktop shortcut is optional. Updating preserves your layouts and
KZones settings. Setup uses GNU tar, gzip and sha256sum.

To run the portable archive instead, use the following commands.

```sh
tar -xzf Tily_VLE-1.1.1-linux-x86_64.tar.gz
cd Tily_VLE-1.1.1-linux-x86_64
./tily-vle
```

## Build from source on Linux

Use the [main branch](https://github.com/WaveboSF/Tily_VLE/tree/main) or
[download its source ZIP](https://github.com/WaveboSF/Tily_VLE/archive/refs/heads/main.zip)
for the updated 1.1.1 editor.

Use Linux with a graphical session, Rust 1.95 or newer, a linker and the usual
Wayland or X11 and OpenGL runtime libraries. A desktop portal provides native
file dialogs. Build with the included dependency lock file.

```sh
cargo test --locked
cargo build --release --locked
./target/release/tily-vle
```

### Build the optional installer

Place the verified Linux TAR.GZ and the matching `SHA256SUMS` from the
release in `releases/1.1.1/`. The installer embeds that archive. With the
locked dependencies cached locally, run the following commands on Linux x86-64.

```sh
tools/build-linux-run.sh --test
tools/build-linux-run.sh
```

The installer and its separate checksum appear beside the archive.
For a glibc 2.31 target use `tools/build-linux-run.sh --zig` with Zig and
cargo-zigbuild installed.

## Manual installation on Linux

Include `$HOME/.local/bin` in the desktop session's PATH. From the extracted
Linux package, run the following commands. For a source build, replace
`./tily-vle` in the first command with `target/release/tily-vle`.

```sh
install -Dm755 ./tily-vle "$HOME/.local/bin/tily-vle"
install -Dm644 tily-vle.desktop "$HOME/.local/share/applications/tily-vle.desktop"
for size in 256 512; do
    install -Dm644 "icons/tily-vle-$size.png" \
        "$HOME/.local/share/icons/hicolor/${size}x${size}/apps/tily-vle-toucan.png"
done
```

KScreen's `kscreen-doctor` supplies resolution, scale, rotation and, when the
display reports its physical dimensions, estimated DPI. The fallback uses
the window system's monitor information. Use **Reload** after changing the
display configuration. On multiple monitors choose the preview display and
move the app to it before entering full screen.

## Edit

- Choose a layout and double-click to edit in full screen. **Edit in window**
  opens a scaled preview. **New layout** creates an independent layout.
- **Basics** offers six starting points. Four more designs per aspect ratio
  (16:9, 16:10, 21:9, 32:9) use 0, 2, 3 or 4 logical pixels of spacing.
  The closest group opens automatically. All groups remain available and
  adapt to portrait orientation.
- Use **Icon gap** to choose a pair of neighbouring windows.
  The list shows the window numbers and the direction of the gap. Drag the
  gold handle, or set **X** and **Width** for a vertical gap and **Y** and
  **Height** for a horizontal gap. The editor switches to free placement.
  Choosing a different pair moves the gap. Choose **None** to remove it.
  Local layouts remember the pair. Geometry-only exports preserve the empty
  space. The **32:9 → With icon gap** template shows an example between
  windows 1 and 2. Desktop icons stay in place.
- **Linked** layouts tile the screen. Click to split a window, hold Shift for
  the other direction, drag a divider or draw a selection and merge.
- **Free placement** allows overlapping windows. Add a 1920 × 1080 placeholder,
  draw one, or move and resize the selected one by its handles. Set X, Y, width
  and height directly. On KDE, switch between screen pixels and Plasma logical pixels.
- **F11** toggles full screen. Use **Transparency** to line up zones with
  the windows behind the editor. Each new edit starts at 50% transparency.
  The tools stay opaque while you adjust the layout.
  Drag their title or the handle on the compact bar to move them.
  **F2** collapses the tools into a small navigation bar and hides zone labels
  in full screen. Press **F2** again to show the tools. **Esc** leaves full
  screen with the draft intact and the tools visible. If drawing or selecting
  zones to merge, **Esc** first cancels that operation. The windowed preview
  stays opaque.
- **Right-click** on the canvas to undo the last edit in either mode.
  **Ctrl+arrow** moves a selected window or divider by one logical pixel.
  **Shift** resizes a free window with the arrow keys. **Ctrl+Z** undoes a
  geometry change, **Ctrl+Shift+Z** redoes it and **Ctrl+S** saves locally.

KZones uses percentage coordinates with logical pixel spacing on the full
screen. The editor previews the rounded frames requested by KZones. Fractional
scaling, window borders and application size constraints can change the final
frame. At 125% scaling, some physical coordinates fall between logical pixels.

## Apply to KDE Plasma

Tily_VLE checks whether [KZones](https://github.com/gerritdevriese/kzones)
is running and has a saved layout. **Apply layout…** can open the KWin
Scripts panel for installation or activation. Return and click **Check again**.
When KZones is using its built-in defaults, confirm the selected layout to
save the first configuration. Existing unreadable settings are left untouched.
Direct transfer uses `kreadconfig6`, `kwriteconfig6`, `busctl` and GNU `timeout`.

Confirming with **OK** promotes an existing layout or replaces the first layout
with the selected design. Other layouts are retained. The change applies to
the KZones configuration for the whole session. The app backs up any existing list,
updates `[Script-kzones] layoutsJson` in `kwinrc`, reloads KZones and verifies
the saved values. It aborts on conflicting edits and attempts to restore the
previous settings if the reload fails. Use the KZones selector while moving a
window or use the KZones shortcuts to place it. Existing windows stay in place
until you tile them.

Direct transfer and placement were tested with KZones 0.9.2
in an isolated KWin Wayland session. Magnetile and PlasmaZones have
JSON export only. Import the file with the target's layout or KZones import
function. These two targets have no end-to-end test here.

## Local data and sharing

Tily_VLE runs locally without a web server or telemetry. Layouts are stored per user.

- Linux uses `$XDG_DATA_HOME/tily-vle`, normally `~/.local/share/tily-vle`.
- Windows uses `%LOCALAPPDATA%\Tily_VLE`.
- macOS uses `~/Library/Application Support/Tily_VLE`.

Language preferences are stored per user. Layout files stay on your computer.

- `layouts.json` holds your library. **Save** leaves Plasma unchanged.
- Windows and macOS use `last-layout.json` to remember the layout selection.
  Window titles and assignments stay in memory.
- `backups/before-*.json` holds previous KZones layout lists. Import a backup
  to recover a design. To restore the entire list, paste its JSON into the
  KZones settings and apply it there.
- **Import** accepts KZones JSON arrays and custom layout JSON
  (rectangular grids and canvases) up to 1 MiB. An optional local copy named
  `templates.json` in the data directory supplies read-only starting layouts.
- **Export** shares the selected layout. The default includes the layout name,
  gap and geometry. Check the name before sharing. Extra metadata can include
  application identifiers.

Run `./release.sh` from the Linux source tree with GNU tar to create a source archive in `dist/`.

## Contributors

[**S.F. WaveboSF**](https://github.com/WaveboSF) builds and maintains Tily_VLE
with help from [**OpenAI Codex**](https://github.com/codex). S.F. designs the
workflow, tests it on real desktops and decides what ships. Codex helps turn
those ideas into Rust, track down bugs, write tests and keep the docs up to date.

The squirrel had one request for the icon gap. 🐿️

> “Please make it wide enough for my desktop icons. I tried to open Tily_VLE
> and clicked the Recycle Bin by mistake. On the bright side, I found last
> winter’s acorns.”

## Acknowledgments

- Thanks to the [Magnetile team](https://github.com/jcearnal/magnetile) for the
  original Visual Layout Editor and to [gerritdevriese and the KZones
  contributors](https://github.com/gerritdevriese/kzones) for window tiling in KDE Plasma.
- Thanks to the [TextureCraft team](https://github.com/storytold/texturecraft)
  for inspiring the fine grain and soft reflections in our brushed metal finish.
- Thanks to the [Rust team](https://github.com/rust-lang/rust) for the language,
  the compiler and the tools we use to build and test Tily_VLE.

## License

Original Tily_VLE code is [MIT licensed](LICENSE). See [NOTICE.md](NOTICE.md)
and **About** for attribution and third-party licenses.
