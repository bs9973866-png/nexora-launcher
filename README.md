# NEXORA Launcher

Minecraft launcher built with Tauri 2 (Rust) + React/TypeScript, Liquid Glass UI.

## Build locally (Windows 10/11 x64)
1. Install Rust (rustup), Node.js 20+, and the Microsoft C++ Build Tools + WebView2.
2. `npm install`
3. `npm run tauri dev` (development) or `npm run tauri build` (installer in `src-tauri/target/release/bundle`).

## Build on GitHub
Push to a repo, then Actions -> "Build NEXORA (Windows x64)" -> Run workflow. Download the installer from the run's artifacts.

## Microsoft login
Register your own Azure AD app (public client, redirect `https://login.live.com/oauth20_desktop.srf`), get it approved for the Minecraft API, and add its ID as the repository secret `NEXORA_MS_CLIENT_ID` (locally: environment variable at build time). Without it Microsoft login is disabled. Never commit secrets.

## CurseForge
Requires your own API key from CurseForge; not integrated yet.

See DEVELOPMENT_STATUS.md for what works and what doesn't.
