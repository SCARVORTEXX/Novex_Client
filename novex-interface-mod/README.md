# NOVEX Interface (Fabric 26.3)

This is the in-game NOVEX interface layer, separate from the NOVEX desktop launcher.

## Implemented in this build

- Adds a NOVEX button to the Minecraft title screen.
- Opens a NOVEX control-centre screen with Overview, Modules, Keybinds, HUD Editor, Profiles and Performance sections.
- Discovers installed Fabric mods and displays their names and versions. This is an informational browser; Fabric Loader does not support safely enabling/disabling arbitrary mods at runtime.
- Saves NOVEX interface preferences locally under `config/novex-interface/settings.properties`.
- Creates local profile snapshots and can load the most recently saved snapshot from `config/novex-interface/profiles`.
- Offers named performance preset selections and stores the selected preset.

## Not implemented yet

- The keybind editor and global NOVEX keybind registration.
- The NOVEX HUD editor and in-game HUD rendering.
- Applying performance presets to Sodium, Lithium, or other mod settings.
- Portable profile import/export and cloud sync.
- Per-mod settings integration or runtime mod toggling.
- A polished final visual design and full in-game compatibility testing.

## Build and validation

The project targets Fabric 26.3 and Java 25. GitHub Actions builds the mod JAR. A successful CI build proves compilation only; the JAR still needs to be installed in a real 26.3 Fabric instance and tested in-game before release.
