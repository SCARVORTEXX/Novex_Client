package org.xirx.novexinterface.screen;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import org.xirx.novexinterface.config.NovexSettings;
import java.io.IOException;
import java.util.List;

/** NOVEX control centre. It owns NOVEX preferences and never rewrites bundled mod configs. */
public final class NovexControlScreen extends Screen {
    private final Screen parent;
    private String activeSection = "Overview";
    private String status = "NOVEX preferences are stored locally.";
    private int modScroll;
    private static final String[] SECTIONS = {"Overview", "Modules", "Keybinds", "HUD Editor", "Profiles", "Performance"};

    public NovexControlScreen(Screen parent) {
        super(Component.literal("NOVEX Client"));
        this.parent = parent;
    }

    @Override
    protected void init() {
        NovexSettings.load();
        int navX = this.width / 2 - 218, navY = this.height / 2 - 105;
        for (int i = 0; i < SECTIONS.length; i++) {
            final String section = SECTIONS[i];
            this.addRenderableWidget(Button.builder(Component.literal(section), button -> {
                activeSection = section; modScroll = 0; rebuildWidgets();
            }).bounds(navX, navY + i * 29, 126, 23).build());
        }
        int centerX = this.width / 2 - 75, actionY = this.height / 2 + 62;
        switch (activeSection) {
            case "Overview" -> this.addRenderableWidget(Button.builder(Component.literal("Use Recommended preset"), button -> {
                NovexSettings.set("performance.preset", "Recommended");
                status = "Recommended NOVEX preset saved.";
            }).bounds(centerX, actionY, 170, 22).build());
            case "Profiles" -> {
                this.addRenderableWidget(Button.builder(Component.literal("Save local"), button -> {
                    try { status = "Saved " + NovexSettings.createProfile().getFileName(); }
                    catch (IOException e) { status = "Save failed: " + e.getMessage(); }
                }).bounds(this.width / 2 - 190, actionY, 90, 22).build());
                this.addRenderableWidget(Button.builder(Component.literal("Load latest"), button -> {
                    try { status = NovexSettings.loadLatestProfile() ? "Latest local profile loaded." : "No local profiles found."; }
                    catch (IOException e) { status = "Load failed: " + e.getMessage(); }
                }).bounds(this.width / 2 - 94, actionY, 90, 22).build());
                this.addRenderableWidget(Button.builder(Component.literal("Export"), button -> {
                    try { status = "Exported " + NovexSettings.exportProfile().getFileName(); }
                    catch (IOException e) { status = "Export failed: " + e.getMessage(); }
                }).bounds(this.width / 2 + 2, actionY, 80, 22).build());
                this.addRenderableWidget(Button.builder(Component.literal("Import latest"), button -> {
                    try { status = NovexSettings.importLatestExport() ? "Latest NOVEX export imported." : "No exported profiles found."; }
                    catch (IOException e) { status = "Import failed: " + e.getMessage(); }
                }).bounds(this.width / 2 + 88, actionY, 104, 22).build());
            }
            case "Performance" -> this.addRenderableWidget(Button.builder(Component.literal("Cycle NOVEX preset"), button -> {
                String[] presets = {"Recommended", "Balanced", "Maximum FPS", "Visual Quality"};
                String current = NovexSettings.get("performance.preset", "Recommended");
                int index = 0;
                for (int i = 0; i < presets.length; i++) if (presets[i].equals(current)) index = i;
                String next = presets[(index + 1) % presets.length];
                NovexSettings.set("performance.preset", next);
                status = "Saved NOVEX preference: " + next + ". Existing mod settings were not changed.";
            }).bounds(centerX, actionY, 170, 22).build());
        }
        this.addRenderableWidget(Button.builder(Component.literal("Done"), button -> onClose())
                .bounds(this.width / 2 + 126, this.height / 2 + 94, 76, 20).build());
    }

    @Override
    public void extractRenderState(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float partialTick) {
        super.extractRenderState(graphics, mouseX, mouseY, partialTick);
        int left = this.width / 2 - 78, center = this.width / 2 + 55;
        centered(graphics, "NOVEX", center, this.height / 2 - 108, 0xFFFFFFFF);
        centered(graphics, activeSection, center, this.height / 2 - 84, 0xFF8DB7FF);
        switch (activeSection) {
            case "Overview" -> {
                line(graphics, "Your NOVEX in-game control centre", left, this.height / 2 - 44, 0xFFEAF0FA);
                line(graphics, "Active NOVEX preset: " + NovexSettings.get("performance.preset", "Recommended"), left, this.height / 2 - 22, 0xFFB8C7DA);
                line(graphics, "NOVEX preferences are stored separately.", left, this.height / 2, 0xFFB8C7DA);
                line(graphics, "Bundled third-party mods and configs stay untouched.", left, this.height / 2 + 20, 0xFF9FE3B0);
            }
            case "Modules" -> {
                line(graphics, "Installed mods", left, this.height / 2 - 51, 0xFFEAF0FA);
                List<String> mods = NovexSettings.installedMods();
                int start = Math.min(modScroll, Math.max(0, mods.size() - 9));
                for (int i = start; i < Math.min(mods.size(), start + 9); i++)
                    line(graphics, mods.get(i), left, this.height / 2 - 30 + (i - start) * 14, 0xFFB8C7DA);
                line(graphics, "Read-only discovery: existing mods remain unchanged.", left, this.height / 2 + 105, 0xFF9FE3B0);
            }
            case "Keybinds" -> {
                line(graphics, "NOVEX keybind editor", left, this.height / 2 - 42, 0xFFEAF0FA);
                line(graphics, "Assignment, search and conflict detection are not wired yet.", left, this.height / 2 - 18, 0xFFFFC27A);
                line(graphics, "Third-party keybinds remain managed by Minecraft and each mod.", left, this.height / 2 + 5, 0xFFB8C7DA);
            }
            case "HUD Editor" -> {
                line(graphics, "NOVEX-owned HUD elements", left, this.height / 2 - 42, 0xFFEAF0FA);
                line(graphics, "Layout, scale, snapping and visibility editor are not wired yet.", left, this.height / 2 - 18, 0xFFFFC27A);
                line(graphics, "Existing HUD mods continue to use their own settings.", left, this.height / 2 + 5, 0xFF9FE3B0);
            }
            case "Profiles" -> {
                line(graphics, "NOVEX local profiles", left, this.height / 2 - 46, 0xFFEAF0FA);
                line(graphics, "Save and load NOVEX preference snapshots.", left, this.height / 2 - 22, 0xFFB8C7DA);
                line(graphics, "Export/import: config/novex-interface/exports.", left, this.height / 2, 0xFFB8C7DA);
                line(graphics, "Third-party mod configuration is not included or overwritten.", left, this.height / 2 + 22, 0xFF9FE3B0);
            }
            case "Performance" -> {
                line(graphics, "NOVEX preset: " + NovexSettings.get("performance.preset", "Recommended"), left, this.height / 2 - 44, 0xFFEAF0FA);
                line(graphics, "Recommended • Balanced • Maximum FPS • Visual Quality", left, this.height / 2 - 20, 0xFFB8C7DA);
                line(graphics, "Preset selection stores a NOVEX preference only; it does not", left, this.height / 2 + 2, 0xFFFFC27A);
                line(graphics, "rewrite Sodium, Lithium or other installed mod settings.", left, this.height / 2 + 20, 0xFFFFC27A);
            }
        }
        centered(graphics, status, center, this.height / 2 + 42, 0xFF9FE3B0);
    }

    private void line(GuiGraphicsExtractor g, String s, int x, int y, int color) { g.text(this.font, s, x, y, color, false); }
    private void centered(GuiGraphicsExtractor g, String s, int x, int y, int color) { g.text(this.font, s, x - this.font.width(s) / 2, y, color, false); }

    @Override
    public void onClose() { this.minecraft.gui.setScreen(parent); }
}
