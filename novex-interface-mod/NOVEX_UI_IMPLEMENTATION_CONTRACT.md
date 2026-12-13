# NOVEX In-Game UI — implementation contract

This document records the approved scope for the NOVEX in-game interface and badge work.

## Non-negotiable compatibility rule

The existing One Client-provided / bundled mods remain unchanged. NOVEX UI features apply to the NOVEX control centre and NOVEX-owned HUD elements only. The interface may discover and display installed mods, and may open a mod's own settings screen where a supported integration exists, but it must not silently replace, reconfigure, disable, rename, or alter third-party mods or their data.

## Approved design

- Full NOVEX identity throughout the in-game NOVEX interface and NOVEX-owned HUD.
- Keep the existing badge design; improve logo sizing and placement only. Badge customization remains fixed.
- Original NOVEX visual design, taking useful interaction ideas from established clients without copying their branding.
- Open the control centre through the title-screen button, a configurable keybind, and a HUD shortcut.
- Modules: categories, search, descriptions, and controls only where a safe supported integration exists. Installed third-party mods remain intact.
- Keybind editor: assignment, search, conflict detection, categories, and NOVEX-owned actions.
- HUD editor: move, resize, enable/disable, snapping and alignment guides for NOVEX-owned HUD elements.
- Performance: presets, recommendations, and per-mod settings only through documented/supported integrations; do not overwrite existing mod preferences.
- Profiles: local profiles, export/import, multiple profiles, and optional automatic switching. Profiles store NOVEX-owned preferences by default.
- Smooth, customizable effects with a low-overhead mode.
- Version coverage: all versions supported by the NOVEX version catalog, with compatible future snapshots attempted separately.
- Loader coverage: Fabric, Quilt, Forge, and NeoForge require loader-specific builds/adapters. Never install a Fabric jar into another loader.

## Safety and truthful capability reporting

Fabric Loader does not provide a safe universal API for toggling arbitrary loaded mods at runtime. The module browser must not pretend that a read-only discovered mod can be enabled or disabled. Third-party settings integrations must be opt-in and version-aware. Any unsupported control must be clearly identified rather than shown as working.

A successful compile is not an in-game compatibility test. Each supported Minecraft version/loader combination needs its own build and launch validation before it is marked supported.
