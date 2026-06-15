#!/usr/bin/env bash
# uwuplsplay installer — registers/unregisters the .uwuplsplay file type
# and the uwupls: URL protocol handler for the current user.

set -u

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APPS_DIR="$HOME/.local/share/applications"
DESKTOP_FILE="$APPS_DIR/uwuplsplay.desktop"
MIME_DIR="$HOME/.local/share/mime/packages"
MIME_FILE="$MIME_DIR/uwuplsplay.xml"
MIMEAPPS="$HOME/.config/mimeapps.list"
CONFIG_DIR="$HOME/.config/uwuplsplay"

# Try to find the binary next to this script.
find_binary() {
    for name in uwuplsplay uwuplsplay-linux; do
        if [ -f "$SCRIPT_DIR/$name" ]; then
            echo "$SCRIPT_DIR/$name"
            return 0
        fi
    done
    return 1
}

do_install() {
    local bin
    if ! bin="$(find_binary)"; then
        echo "  ! could not find 'uwuplsplay' or 'uwuplsplay-linux' in $SCRIPT_DIR"
        read -rp "  enter full path to the uwuplsplay binary: " bin
        if [ ! -f "$bin" ]; then
            echo "  binary not found, aborting."
            return
        fi
    fi
    bin="$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")"
    chmod +x "$bin"

    mkdir -p "$APPS_DIR" "$MIME_DIR"

    cat > "$DESKTOP_FILE" <<EOF
[Desktop Entry]
Name=uwuplsplay
Exec=$bin %u
MimeType=application/x-uwuplsplay;x-scheme-handler/uwupls;
Type=Application
NoDisplay=true
EOF
    echo "  - created $DESKTOP_FILE"

    cat > "$MIME_FILE" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-uwuplsplay">
    <comment>uwuplsplay stream link</comment>
    <glob pattern="*.uwuplsplay"/>
  </mime-type>
</mime-info>
EOF
    echo "  - created mime type definition"

    update-mime-database "$HOME/.local/share/mime" >/dev/null 2>&1
    echo "  - updated mime database"

    xdg-mime default uwuplsplay.desktop application/x-uwuplsplay
    xdg-mime default uwuplsplay.desktop x-scheme-handler/uwupls
    echo "  - registered .uwuplsplay file type and uwupls: protocol"

    update-desktop-database "$APPS_DIR" >/dev/null 2>&1
    echo "  - updated desktop database"

    echo
    echo "  done! .uwuplsplay files and uwupls: links now open with uwuplsplay."
    echo "  using binary: $bin"
}

do_uninstall() {
    if [ -f "$MIME_FILE" ]; then
        rm -f "$MIME_FILE"
        update-mime-database "$HOME/.local/share/mime" >/dev/null 2>&1
        echo "  - removed mime type definition"
    else
        echo "  - mime type definition not found, skipping"
    fi

    if [ -f "$DESKTOP_FILE" ]; then
        rm -f "$DESKTOP_FILE"
        echo "  - removed $DESKTOP_FILE"
    else
        echo "  - desktop file not found, skipping"
    fi

    if [ -f "$MIMEAPPS" ]; then
        sed -i.bak \
            -e '/uwuplsplay/d' \
            -e '/x-uwuplsplay/d' \
            -e '/x-scheme-handler\/uwupls/d' \
            "$MIMEAPPS"
        rm -f "${MIMEAPPS}.bak"
        echo "  - cleaned $MIMEAPPS"
    fi

    update-desktop-database "$APPS_DIR" >/dev/null 2>&1
    echo "  - updated desktop database"

    if [ -d "$CONFIG_DIR" ]; then
        read -rp "  remove config directory $CONFIG_DIR? [y/N]: " yn
        if [[ "$yn" =~ ^[Yy]$ ]]; then
            rm -rf "$CONFIG_DIR"
            echo "  - removed config directory"
        fi
    fi

    echo
    echo "  done! uwuplsplay handlers have been removed."
    echo "  the binary itself was not removed."
}

while true; do
    echo
    echo "  uwuplsplay installer"
    echo
    echo "  [1] install    register .uwuplsplay and uwupls: handlers"
    echo "  [2] uninstall  remove handlers and registrations"
    echo "  [0] exit"
    echo
    read -rp "  > " choice

    case "$choice" in
        1) do_install ;;
        2) do_uninstall ;;
        0|"") exit 0 ;;
        *) echo "  invalid option" ;;
    esac
done
