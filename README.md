# <img src="icons/tily-vle-256.png" width="64" height="64" alt="Toucan and squirrel"> Tily_VLE

Tily_VLE is a native Rust window layout editor for Linux, Windows 11 and macOS. Design a layout
over the desktop in full screen or use a window that preserves the monitor's
aspect ratio. The interface follows the system language at startup (German or
English, with English as fallback). The brushed metal surfaces follow the
system light or dark palette while the app runs.

![Tily_VLE showing four equal windows in a 2 × 2 layout on a 32:9 display](docs/four-corners.png)

## Downloads

| Platform | Download | Getting started |
| --- | --- | --- |
| Linux x86-64 | [TAR.GZ](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-linux-x86_64.tar.gz) | Extract and run `./tily-vle`. KZones is a separate install for KDE Plasma. |
| Windows 11 x64 | [ZIP](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-Windows11-x64.zip) | Extract the ZIP and open `tily-vle.exe`. No Tily_VLE installer is required. |
| macOS, Apple silicon and Intel | [Universal ZIP](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/Tily_VLE-1.1.1-macOS-universal.zip) | Extract the ZIP and move `Tily_VLE.app` to Applications. |

[SHA256SUMS for all three downloads](https://github.com/WaveboSF/Tily_VLE/releases/download/v1.1.1/SHA256SUMS)

The Windows executable is unsigned and needs the Visual C++ v14 x64 runtime
(`VCRUNTIME140.dll`). The Mac app is ad hoc signed, without a Developer ID
signature or notarization. Windows or macOS may warn or block startup.
Keep your system protections enabled. Checksums verify that the downloaded
bytes match the release.

On macOS, only arranging other apps' windows requires Accessibility permission.
You can edit layouts without it. On Windows and macOS, use **Arrange windows**
to assign open windows to positions and **Restore positions** to undo the move
before closing the dialog.

Saved layouts persist across restarts. On Linux, an applied KZones layout
also stays in its configuration. Tily_VLE does not register for automatic
startup, reopen applications or reapply window assignments at login.

The public source tree and build instructions cover Linux. The Windows and
macOS editions are distributed as binaries only. Tily_VLE is independent of
the operating system vendors.

## Check your download

Save the package and `SHA256SUMS` in the same folder. Run the command for
your system from that folder. Stop if the checksum differs.

**Linux**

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

```sh
tar -xzf Tily_VLE-1.1.1-linux-x86_64.tar.gz
cd Tily_VLE-1.1.1-linux-x86_64
./tily-vle
```

## Build from source on Linux

Use Linux with a graphical session, Rust 1.95 or newer, a linker and the usual
Wayland or X11 and OpenGL runtime libraries. A desktop portal provides native
file dialogs. Build with the included dependency lock file.

```sh
cargo test --locked
cargo build --release --locked
./target/release/tily-vle
```

## Install on Linux for your user account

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
- **F11** toggles full screen. **F2** hides or reveals the tool window.
  **Ctrl+arrow** moves a selected window or divider by one logical pixel.
  **Shift** resizes a free window with the arrow keys. **Ctrl+Z** undoes a
  geometry change, **Ctrl+Shift+Z** redoes it and **Ctrl+S** saves locally.

KZones uses percentage coordinates with logical pixel spacing on the full
screen. The editor previews the rounded frames requested by KZones. Fractional
scaling, window borders and application size constraints can change the final
frame. At 125% scaling, some physical coordinates fall between logical pixels.

## Apply to KDE Plasma

Install and enable [KZones](https://github.com/gerritdevriese/kzones)
separately. Save a layout in its configuration at least once. Direct transfer
uses `kreadconfig6`, `kwriteconfig6`, `busctl` and GNU `timeout` in your session.

**Apply to KZones** promotes an existing layout or replaces the first layout
with the selected design. Other layouts are retained. The change applies to
the KZones configuration for the whole session. The app backs up the old list,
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
