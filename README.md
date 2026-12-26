<p align="center">
  <img src="src-tauri/icons/128x128.png" alt="SteamDrop Hub logo" width="84" />
</p>

<h1 align="center">SteamDrop Hub</h1>

<p align="center">
  Minimal desktop app built with Tauri, Rust, React, and TypeScript to track remaining Steam trading card drops.
</p>

<p align="center">
  <img src="docs/screenshot.png" alt="SteamDrop Hub screenshot" width="100%" />
</p>

## Features

- Sign in directly via a built-in Steam login window (supports QR and Steam Guard), or paste `steamLoginSecure` manually.
- Reads games with remaining card drops from your Steam badges page.
- Clean Steam-themed view showing total cards remaining and a responsive cover grid.
- Pulls your Steam avatar automatically when signed in.
- Search and sort by most drops, name, or least playtime.
- Game covers via SteamGridDB (optional API key) with fallback chain: Steam CDN vertical cover, header image, and centered title card.
- Stores settings and cover cache locally under `~/.config/steamdrop-hub/config.json` (Linux) or `%APPDATA%\steamdrop-hub\config.json` (Windows).

## Privacy

This app never reads or stores your Steam password. The built-in login window opens Steam's official login page and only saves the `steamLoginSecure` session cookie locally so it can read your badges page.

Note: Steam OpenID only returns your SteamID64, not a session cookie, so it cannot check remaining card drops on its own.

## System requirements (Ubuntu / Linux Mint)

```bash
sudo apt update && sudo apt install -y \
  git build-essential pkg-config libssl-dev patchelf \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
```

## Development

```bash
npm install
npm run tauri dev
```

## Builds (.deb, AppImage, .exe, .msi)

Local build (outputs packages under `src-tauri/target/release/bundle/`):

```bash
npm run tauri build
```

Automated GitHub Releases: pushing a tag like `v0.1.0` runs `.github/workflows/release.yml` to build Linux (`.deb`, `.AppImage`) and Windows (`.exe`, `.msi`) packages into a draft release.

## Note

AI tools were used during development to assist with code review and UI generation.

## License

MIT - Made by [Volkihaar](https://github.com/Volkihaar).
