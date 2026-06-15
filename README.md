# uwuplsplay

Opens Stremio stream links in mpv via the `uwupls:` URL protocol (or a `.uwuplsplay` file, if you prefer that flow).

## How it works

1. Install the Tampermonkey script in your browser
2. Right-click any stream in Stremio web — your browser hands the link off to uwuplsplay via `uwupls:<url>`
3. mpv opens, or the stream is added to the existing playlist

## Install

Download the binary **and** the matching install script for your platform from the [releases page](../../releases).

### Linux

```bash
chmod +x uwuplsplay-linux install.sh
mv uwuplsplay-linux uwuplsplay   # optional, install.sh will pick up either name
./install.sh
```

Choose **install** from the menu. This registers:

- `application/x-uwuplsplay` (for `.uwuplsplay` files)
- `x-scheme-handler/uwupls` (for `uwupls:` links)

both pointed at the binary in the same directory. Run `./install.sh` again any time to uninstall.

> **Note:** `xdg-mime` may print `qtpaths: command not found` during install — this is a harmless warning from `xdg-utils` on systems without Qt's `qtpaths` (common on Bazzite/KDE setups). It still falls back correctly.

**Verify it worked:**

```bash
xdg-mime query default x-scheme-handler/uwupls   # should print uwuplsplay.desktop
xdg-open "uwupls:https://example.com/test.m3u8" # should open mpv
```

### Windows

Place `uwuplsplay-windows.exe` and `install.bat` in the same folder (anywhere permanent, e.g. `C:\Program Files\uwuplsplay\`), then run `install.bat`.

Choose **install** from the menu. This registers the `uwupls:` protocol and the `.uwuplsplay` file association under `HKEY_CURRENT_USER` — no admin rights needed. Run `install.bat` again any time to uninstall.

Then run `uwuplsplay.exe --config` to configure settings.

## First run

On first run uwuplsplay opens the config screen to set:

- **mpv path** — auto-detected from PATH and common locations
- **auto-delete** — delete `.uwuplsplay` files after playing (n/a for `uwupls:` links)

## Commands

```
uwuplsplay --config     open config screen
uwuplsplay --version    print version
```

Installing/uninstalling the `.uwuplsplay` and `uwupls:` handlers is done via `install.sh` (Linux) or `install.bat` (Windows), bundled with each release.

## Tampermonkey script

Install `uwuplsplay.user.js` into Tampermonkey. A `▶ uwuplsplay: on` button appears bottom-left of Stremio web. Right-click any stream — your browser will prompt to open it with uwuplsplay. Toggle the script on/off with **Shift+U** (or click the button). Hover the button to see the current mode.

By default it hands streams off via the `uwupls:` protocol. If that's not registered yet (e.g. still setting up on Windows) or isn't working, open the Tampermonkey extension menu and click **uwuplsplay: switch to .uwuplsplay file mode** — right-clicking then downloads a `.uwuplsplay` file you open manually. Click the menu item again to switch back.

> **Browser permission prompt:** the first time you trigger a `uwupls:` link, Chrome/Brave shows an "Open uwuplsplay?" dialog — tick **Always allow** (or **Remember my choice**) so it doesn't prompt every time. Firefox may need the protocol enabled via `about:config` (`network.protocol-handler.expose.uwupls` → `true`), or it will show a similar one-time prompt.

## Config location

- **Linux:** `~/.config/uwuplsplay/config.json`
- **Windows:** `%APPDATA%\uwuplsplay\config.json`

## Shared socket with stremio-cliuwu

Both apps share the same mpv IPC socket. If stremio-cliuwu already has mpv open, browser streams add to the same playlist.
