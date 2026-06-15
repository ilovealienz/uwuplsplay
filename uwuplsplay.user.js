// ==UserScript==
// @name         uwuplsplay — open Stremio streams in mpv
// @namespace    http://tampermonkey.net/
// @version      0.3.0
// @description  Right-click a stream in Stremio web to open it in mpv via uwuplsplay (uwupls: protocol or .uwuplsplay file)
// @author       ilovealienz
// @match        https://web.stremio.com/*
// @grant        GM_registerMenuCommand
// @grant        GM_unregisterMenuCommand
// ==/UserScript==

(function () {
    'use strict';

    let enabled = localStorage.getItem('uwuplsplayEnabled') !== 'false';

    // mode: 'protocol' -> uwupls:<url> (default), 'file' -> download a .uwuplsplay file
    let mode = localStorage.getItem('uwuplsplayMode') === 'file' ? 'file' : 'protocol';

    // ── Toggle button ─────────────────────────────────────────────────────────

    const toggle = document.createElement('div');
    Object.assign(toggle.style, {
        position: 'fixed',
        bottom: '10px',
        left: '10px',
        zIndex: '9999',
        padding: '5px 12px',
        background: enabled ? '#7b2d8b' : '#1a1a1a',
        color: '#fff',
        fontSize: '12px',
        fontFamily: 'monospace',
        borderRadius: '6px',
        cursor: 'pointer',
        userSelect: 'none',
        transition: 'all 0.2s',
        border: '1px solid rgba(255,255,255,0.1)',
    });

    function renderToggle() {
        toggle.textContent = `▶ uwuplsplay: ${enabled ? 'on' : 'off'}`;
        toggle.title = `mode: ${mode === 'file' ? '.uwuplsplay file' : 'uwupls: protocol'} — click to toggle on/off (Shift+U), use the Tampermonkey menu to change mode`;
        toggle.style.background = enabled ? '#7b2d8b' : '#1a1a1a';
    }
    renderToggle();

    toggle.addEventListener('click', () => {
        enabled = !enabled;
        localStorage.setItem('uwuplsplayEnabled', enabled);
        renderToggle();
    });

    function updateVisibility() {
        toggle.style.display = location.hash.startsWith('#/player') ? 'none' : 'block';
    }
    updateVisibility();
    window.addEventListener('hashchange', updateVisibility);
    new MutationObserver(updateVisibility).observe(document.body, { childList: true, subtree: true });
    document.body.appendChild(toggle);

    // Shift+U to toggle on/off
    document.addEventListener('keydown', e => {
        if (e.shiftKey && e.key === 'U') toggle.click();
    });

    // ── Mode toggle (Tampermonkey menu) ───────────────────────────────────────

    let modeMenuId = null;
    function registerModeMenu() {
        if (modeMenuId !== null && typeof GM_unregisterMenuCommand === 'function') {
            GM_unregisterMenuCommand(modeMenuId);
        }
        const label = mode === 'file'
            ? 'uwuplsplay: switch to uwupls: protocol mode'
            : 'uwuplsplay: switch to .uwuplsplay file mode';

        if (typeof GM_registerMenuCommand === 'function') {
            modeMenuId = GM_registerMenuCommand(label, () => {
                mode = mode === 'file' ? 'protocol' : 'file';
                localStorage.setItem('uwuplsplayMode', mode);
                renderToggle();
                registerModeMenu();
            });
        }
    }
    registerModeMenu();

    // ── Stream interception ───────────────────────────────────────────────────

    document.addEventListener('contextmenu', () => {
        if (!enabled) return;

        setTimeout(() => {
            const copyBtn = [...document.querySelectorAll('div')]
                .find(el => el?.innerText?.trim().toLowerCase() === 'copy stream link');

            if (!copyBtn) return;
            copyBtn.click();

            setTimeout(async () => {
                try {
                    const url = await navigator.clipboard.readText();
                    if (!url.startsWith('http')) return;

                    if (mode === 'file') {
                        let title =
                            document.querySelector('img.logo-X3hTV[title]')?.getAttribute('title')?.trim() ||
                            document.querySelector('.meta-info-container-ub8AH > div')?.textContent?.trim() ||
                            document.title;

                        title = title.replace(/[^\w\d\s\-\.]/g, '').trim().slice(0, 60) || 'stream';

                        const blob = new Blob([url], { type: 'text/plain' });
                        const a = document.createElement('a');
                        a.href = URL.createObjectURL(blob);
                        a.download = `${title}.uwuplsplay`;
                        a.click();
                        URL.revokeObjectURL(a.href);
                    } else {
                        // Hand off to the uwuplsplay protocol handler, which forwards
                        // the stream to mpv (launching it if needed).
                        window.location.href = 'uwupls:' + encodeURIComponent(url);
                    }
                } catch (err) {
                    console.error('[uwuplsplay]', err);
                }
            }, 500);
        }, 150);
    });
})();
