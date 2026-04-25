# uwuplsplay

Opens `.uwuplsplay` stream links in mpv. Works alongside [stremio-cliuwu](https://github.com/ilovealienz/stremio-cliuwu) — shares the same mpv IPC socket so streams from the browser add to the same playlist.

## How it works

1. Install the Tampermonkey script in your browser
2. Right-click any stream in Stremio web — it saves a `.uwuplsplay` file
3. Open the file — mpv opens or the stream is added to the existing playlist

## Install

Download the binary for your platform from the [releases page](../../releases).

### Linux

```bash
sudo cp uwuplsplay-linux /usr/local/bin/uwuplsplay
sudo chmod +x /usr/local/bin/uwuplsplay
uwuplsplay --install
```

### Windows

1. Copy `uwuplsplay-windows.exe` somewhere permanent e.g. `C:\Program Files\uwuplsplay\uwuplsplay.exe`
2. Register file association (PowerShell as Administrator):

```powershell
$exe = "C:\Program Files\uwuplsplay\uwuplsplay.exe"
cmd /c "assoc .uwuplsplay=uwuplsplay"
cmd /c "ftype uwuplsplay=`"$exe`" `"%1`""
```

yknow or just click open file, choose the .exe and then in chrome or whateber just right click always open this file type.

3. Run `uwuplsplay.exe --config` to configure settings

## First run

On first run uwuplsplay opens the config screen to set:

- **mpv path** — auto-detected from PATH and common locations
- **auto-delete** — delete `.uwuplsplay` files after playing

## Commands

```
uwuplsplay --config     open config screen
uwuplsplay --install    register file association (Linux only)
uwuplsplay --uninstall  remove file association (Linux only)
uwuplsplay --version    print version
```

## Tampermonkey script

Install `uwuplsplay.user.js` into Tampermonkey. A `▶ uwuplsplay: on` button appears bottom-left of Stremio web. Right-click any stream to save a `.uwuplsplay` file. Toggle with **Shift+U**.

> **Note:** Firefox may not automatically open `.uwuplsplay` files. Use Brave or Chrome for the best experience, or open the downloaded file manually.

## Config location

- **Linux:** `~/.config/uwuplsplay/config.json`
- **Windows:** `%APPDATA%\uwuplsplay\config.json`

## Shared socket with stremio-cliuwu

Both apps share the same mpv IPC socket. If stremio-cliuwu already has mpv open, browser streams add to the same playlist.
