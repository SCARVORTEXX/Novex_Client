# NOVEX Interface (Fabric 26.3)

The NOVEX in-game control centre is a separate client-side layer. It does not replace or reconfigure the mods already bundled with the launcher.

## Implemented in source

- Title-screen NOVEX button.
- Configurable NOVEX Control Centre key mapping (default **N**), registered with Fabric and available in Minecraft Options → Controls; the Keybinds panel links directly to Minecraft's conflict-aware controls editor.
- Overview, Modules, Keybinds, HUD Editor, Profiles and Performance sections.
- Installed Fabric mod discovery (read-only names and versions).
- NOVEX-owned HUD marker rendered before the chat layer and correctly respects Minecraft's F1 HUD-hidden state.
- HUD marker visibility toggle and position adjustment/reset controls.
- Local NOVEX settings under `config/novex-interface/settings.properties`.
- Local profile snapshots and latest-profile load.
- Portable NOVEX preference export/import under `config/novex-interface/exports`.
- Named NOVEX performance preference presets.

## Compatibility boundaries

- Existing bundled third-party mods and their settings are left intact.
- The Modules page discovers installed mods but does not claim to toggle arbitrary loaded mods. Fabric Loader has no safe universal runtime toggle API.
- Performance presets currently store NOVEX preferences only. They do not automatically rewrite Sodium, Lithium or other mod settings.
- Profiles contain NOVEX interface preferences; third-party mod configurations are intentionally not copied or overwritten.
- The HUD editor currently provides visibility and directional position controls. Drag-and-drop, resize, snapping guides and advanced HUD widgets remain future work.

## Build and validation

Target: Fabric 26.3, Java 25, Fabric API 0.169.0+26.3. The interface build declares Fabric API as a compile dependency and as a required runtime mod. GitHub Actions builds the JAR. A successful CI build confirms compilation only. A real Minecraft 26.3 launch and in-game test are still required before calling the mod release-ready.
