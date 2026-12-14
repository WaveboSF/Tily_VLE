# <img src="icons/tily-vle-256.png" width="64" height="64" alt="Toucan and squirrel"> Tily_VLE

Tily_VLE is a native Rust window layout editor for Linux, Windows 11 and macOS. Design a layout
over the desktop in full screen or use a window that preserves the monitor's
aspect ratio. The interface follows the system language at startup (German or
English, with English as fallback). The brushed metal surfaces follow the
system light or dark palette while the app runs.

![Tily_VLE showing four equal windows in a 2 × 2 layout on a 32:9 display](docs/four-corners.png)

## Downloads

**[Tily_VLE 1.1.1](https://github.com/WaveboSF/Tily_VLE/releases/tag/v1.1.1) · Updated 14 December 2026**

All four downloads keep the same version number. Download the matching
checksum file again when you update. The current builds include adjustable
full-screen transparency, right-click undo and a shared **Apply layout…** view.

| Platform | Download | Getting started |
| --- | --- | --- |
| Linux x86-64 · KDE Plasma | [**Graphical installer (.run)**](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-Setup-amd64.run) | In Dolphin, open **Properties → Permissions**, allow execution, then double-click the file and choose **Install** or **Update**. |
| Linux x86-64 · Portable | [TAR.GZ](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-linux-x86_64.tar.gz) | Extract and run `./tily-vle`. |
| Windows 11 x64 | [ZIP](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-Windows11-x64.zip) | Extract the ZIP and open `tily-vle.exe`. No Tily_VLE installer is required. |
| macOS, Apple silicon and Intel | [Universal ZIP](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-macOS-universal.zip) | Extract the ZIP and move `Tily_VLE.app` to Applications. |

[SHA-256 for the Linux installer](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-Setup-amd64.run.sha256) · [SHA256SUMS for the three archives](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/SHA256SUMS)

## Apply a layout

Select a layout and choose **Apply layout…**. Review it in the main window.
**Cancel** returns to the layout list. **OK** applies the layout and closes
Tily_VLE on success. If something needs attention, the app stays open.

> [!IMPORTANT]
> **Zone Overlay and Zone Selector are available only on Linux with KDE Plasma and KZones.**
> On Windows 11 and macOS, Tily_VLE moves the windows you select once.

| Platform | While dragging a window | After you press **OK** |
| --- | --- | --- |
| Linux · KDE Plasma | KZones can show targets immediately, at the top edge, or both. | KZones uses the chosen layout. Drag each window to its target. |
| Windows 11 | Windows Snap can show its own layouts at the top edge. | Tily_VLE places the selected windows in their numbered positions. |
| macOS | macOS controls edge tiling. | Tily_VLE places the selected windows with your Accessibility permission. |

### First use on KDE Plasma

You can design, save and export layouts without KZones. To apply a layout
directly, you need the separate [KZones KWin script](https://github.com/gerritdevriese/kzones#installation).

1. Choose a layout in Tily_VLE and click **Apply layout…**.
2. If KZones is missing or disabled, click **Open KWin Scripts**. Use **Get New…** to install KZones if needed. Enable it, click **Apply**, then return to Tily_VLE and click **Check again**.
3. Review the preview and click **OK**. Tily_VLE saves the layout and reloads KZones.

### Why do the drop targets appear only at the top?

Two computers can use the same layout and show different targets. Open
**System Settings → Window Management → KWin Scripts → KZones**.
In KZones 0.9.2 you can enable either or both of these options.

- **Show zones as soon as you drag.** Turn on **Enable Zone Overlay**. Under
  **Show overlay when**, select **I start moving a window**. Drag a window
  by its title bar and release it over the highlighted zone.
- **Choose a zone at the top edge.** Turn on **Enable Zone Selector**.
  Drag a window to the top of the screen and choose a field in a thumbnail.

```text
       Zone Overlay                     Zone Selector
  ┌───────────────┬────────┐     ┌──────┬──────┬───┬──────┐
  │               │        │     │      │      │2 ◀│      │
  │               │   2 ◀  │     │      │  1   ├───┤      │
  │       1       ├────────┤     │      │      │ 3 │      │
  │               │        │     │      └──────┴───┘      │
  │               │   3    │     │                        │
  └───────────────┴────────┘     └────────────────────────┘
```

Click **Apply** in KDE. Tily_VLE leaves these preferences unchanged.

### Windows and macOS

Use **Apply layout…** to assign open, resizable windows to numbered positions.
**Auto-assign** fills positions in list order. Review the choices before pressing **OK**.

On macOS, choose **Allow window control…** and enable Tily_VLE in
**Privacy & Security → Accessibility**. macOS may ask again after an update.
You can edit layouts without granting access to other windows.

The Windows executable is unsigned and needs the Visual C++ v14 x64 runtime
(`VCRUNTIME140.dll`). The Mac app is ad hoc signed, without a Developer ID
signature or notarization. Windows or macOS may warn or block startup.
Keep your system protections enabled. Checksums verify that the downloaded
bytes match the release.

Saved layouts persist across restarts. On Linux, an applied KZones layout
also stays in its configuration. Tily_VLE does not register for automatic
startup, reopen applications or reapply window assignments at login.

The [Linux source](#build-from-source-on-linux) is available under the MIT license.
Windows and macOS editions are distributed as binaries only.
Tily_VLE is independent of the operating system vendors.

## Check your download

Save the package and the corresponding checksum file in the same folder.
Run the matching command from that folder. Stop if the checksum differs.

**Linux installer** (`.run` and `.run.sha256`)

```sh
sha256sum --check Tily_VLE-1.1.1-Setup-amd64.run.sha256
```

For the three archives, download `SHA256SUMS`.

**Linux archive**

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

**Windows 11 (PowerShell)**

```powershell
$file = 'Tily_VLE-1.1.1-Windows11-x64.zip'
$actual = (Get-FileHash -Algorithm SHA256 $file).Hash.ToLowerInvariant()
if (-not ((Get-Content SHA256SUMS) -contains "$actual  $file")) { throw 'Checksum mismatch' }
```

**macOS**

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
for the updated 1.1.1 editor. GitHub’s automatic source archives on the
v1.1.1 release page still point to the original tag.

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
- **Linked** layouts tile the screen. Click to split a window, hold Shift for
  the other direction, drag a divider or draw a selection and merge.
- **Free placement** allows overlapping windows. Add a 1920 × 1080 placeholder,
  draw one, or move and resize the selected one by its handles. Set X, Y, width
  and height directly. Switch between screen pixels and Plasma logical pixels.
- **F11** toggles full screen. Adjust **Transparency** from 0% to 95% to
  line up zones with the windows behind the editor. Each new edit starts at
  80% in full screen. The windowed preview stays opaque.
- **F2** hides or shows the tools and, in full screen, the zone labels.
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

The following files are stored locally.

- `layouts.json` holds your library. **Save** leaves Plasma unchanged.
- `backups/before-*.json` holds previous KZones layout lists. Import a backup
  to recover a design. To restore the entire list, paste its JSON into the
  KZones settings and apply it there.
- **Import** accepts KZones JSON arrays and custom layout JSON
  (rectangular grids and canvases) up to 1 MiB. An optional local copy named
  `templates.json` in the data directory supplies read-only starting layouts.
- **Export** shares the selected layout. The default includes the layout name,
  gap and geometry. Check the name before sharing. Extra metadata can include
  application identifiers.

Run `./release.sh` with GNU tar to create a source-only archive in `dist/`.

## Contributors

[**S.F. WaveboSF**](https://github.com/WaveboSF) built Tily_VLE together with
[**OpenAI Codex**](https://github.com/openai/codex). S.F. designs the workflow,
tries it out on real windows and decides what ships. Codex helps turn those
ideas into Rust, track down stubborn bugs, write tests and keep the docs up to date.

Codex calls it a one-pixel gap. S.F. calls it a bug. The squirrel calls it a
studio apartment and has already put up curtains. 🐿️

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
