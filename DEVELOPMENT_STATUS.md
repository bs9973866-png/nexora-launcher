# DEVELOPMENT STATUS

**Nothing here has been compiled or run yet.** The authoring environment had no Rust toolchain and no network. Expect compile errors on first `cargo build`/`tsc`; fix them first.

## Written (unverified)
- Tauri 2 shell, SQLite DB, Liquid Glass CSS, loading screen, sidebar, title bar (uses the supplied NEXORA logo + generated icons)
- Accounts: Microsoft flow (needs own client ID, manual code paste), Ely.by password login, Offline accounts (offline UUID)
- Vanilla version install (client, libraries, first 500 assets only), launch command (no natives extraction, no rules/OS filtering, no arguments templating)
- Profiles, Modrinth search/install for mods, shaders, resource packs (SHA-1 checked), enable/disable/delete, update check
- Quick Optimization (Fabric/Quilt, live Modrinth availability check, 4 presets)
- Version Manager, Settings pages

## Not done
- Skin Studio, 3D viewer + animations, Cape Studio (stubs)
- Modpack import/export (.mrpack, CurseForge), CurseForge API
- Fabric/Forge/NeoForge/Quilt installation (loader args ignored by install_version)
- Launch: library `rules`/natives extraction, full assets download, Java auto-selection per MC version, saved JVM args/settings applied, token refresh before launch, Microsoft token storage in OS keychain (currently plaintext in SQLite)
- Installed-mods page, mod dependency auto-install, conflict check, i18n, tests
