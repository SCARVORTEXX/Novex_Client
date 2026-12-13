package org.xirx.novexinterface.screen;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import org.xirx.novexinterface.config.NovexSettings;

import java.io.IOException;
import java.util.List;

public final class NovexControlScreen extends Screen {
    private final Screen parent;
    private String activeSection = "Overview";
    private String status = "Your NOVEX settings are stored locally.";
    private int modScroll;

    public NovexControlScreen(Screen parent) {
        super(Component.literal("NOVEX Client"));
        this.parent = parent;
    }

    @Override
    protected void init() {
        NovexSettings.load();
        int left = this.width / 2 - 210;
        int top = this.height / 2 - 104;
        String[] sections = {"Overview", "Modules", "Keybinds", "HUD Editor", "Profiles", "Performance"};
        for (int i = 0; i < sections.length; i++) {
            final String section = sections[i];
            this.addRenderableWidget(Button.builder(Component.literal(section), button -> {
                activeSection = section;
                modScroll = 0;
                rebuildWidgets();
            }).bounds(left, top + i * 27, 116, 22).build());
        }

        int actionX = this.width / 2 - 70;
        int actionY = this.height / 2 + 65;
        if (activeSection.equals("Overview")) {
            this.addRenderableWidget(Button.builder(Component.literal("Recommended preset"), button -> {
                NovexSettings.set("performance.preset", "Recommended");
                status = "Recommended preset selected and saved.";
            }).bounds(actionX, actionY, 150, 22).build());
        } else if (activeSection.equals("Profiles")) {
            this.addRenderableWidget(Button.builder(Component.literal("Save local profile"), button -> {
                try {
                    status = "Saved " + NovexSettings.createProfile().getFileName();
                } catch (IOException exception) {
                    status = "Could not save profile: " + exception.getMessage();
                }
            }).bounds(actionX - 80, actionY, 150, 22).build());
            this.addRenderableWidget(Button.builder(Component.literal("Load local"), button -> {
                try {
                    status = NovexSettings.loadLatestProfile()
                            ? "Latest local profile loaded."
                            : "No saved profiles were found.";
                } catch (IOException exception) {
                    status = "Could not load profile: " + exception.getMessage();
                }
            }).bounds(this.width / 2 - 180, actionY, 112, 22).build());
            this.addRenderableWidget(Button.builder(Component.literal("Export profile"), button -> {
                try {
                    status = "Exported " + NovexSettings.exportProfile().getFileName()
                            + " to config/novex-interface/exports.";
                } catch (IOException exception) {
                    status = "Could not export profile: " + exception.getMessage();
                }
            }).bounds(this.width / 2 - 62, actionY, 112, 22).build());
            this.addRenderableWidget(Button.builder(Component.literal("Import export"), button -> {
                try {
                    status = NovexSettings.importLatestExport()
                            ? "Latest exported profile imported."
                            : "No exported profiles found.";
                } catch (IOException exception) {
                    status = "Could not import profile: " + exception.getMessage();
                }
            }).bounds(this.width / 2 + 56, actionY, 112, 22).build());
        } else if (activeSection.equals("Performance")) {
            this.addRenderableWidget(Button.builder(Component.literal("Cycle performance preset"), button -> {
                String[] presets = {"Recommended", "Balanced", "Maximum FPS", "Visual Quality"};
                String current = NovexSettings.get("performance.preset", "Recommended");
                int index = 0;
                for (int i = 0; i < presets.length; i++) if (presets[i].equals(current)) index = i;
                String next = presets[(index + 1) % presets.length];
                NovexSettings.set("performance.preset", next);
                status = "Saved preset: " + next + ". Mod-specific tuning is not applied yet.";
            }).bounds(actionX - 15, actionY, 190, 22).build());
        }
        this.addRenderableWidget(Button.builder(Component.literal("Done"), button -> this.onClose())
                .bounds(this.width / 2 + 115, this.height / 2 + 91, 90, 20).build());
    }

    @Override
    public void extractRenderState(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float partialTick) {
        super.extractRenderState(graphics, mouseX, mouseY, partialTick);
        int contentX = this.width / 2 - 60;
        drawCentered(graphics, "NOVEX CLIENT", this.width / 2 + 60, this.height / 2 - 106, 0xFFFFFFFF);
        drawCentered(graphics, activeSection, this.width / 2 + 60, this.height / 2 - 82, 0xFF8DB7FF);
        switch (activeSection) {
            case "Overview" -> {
                drawLine(graphics, "Your in-game NOVEX control centre", contentX, this.height / 2 - 42, 0xFFE5EAF2);
                drawLine(graphics, "Preset: " + NovexSettings.get("performance.preset", "Recommended"), contentX, this.height / 2 - 22, 0xFFB8C7DA);
                drawLine(graphics, "Local settings are saved in config/novex-interface.", contentX, this.height / 2 - 2, 0xFF9AA7B8);
            }
            case "Modules" -> {
                drawLine(graphics, "Installed Fabric mods (discovery view)", contentX, this.height / 2 - 48, 0xFFE5EAF2);
                List<String> mods = NovexSettings.installedMods();
                int start = Math.min(modScroll, Math.max(0, mods.size() - 8));
                for (int i = start; i < Math.min(mods.size(), start + 8); i++) {
                    drawLine(graphics, mods.get(i), contentX, this.height / 2 - 28 + (i - start) * 15, 0xFFB8C7DA);
                }
                drawLine(graphics, "Runtime enable/disable is not supported by Fabric Loader.", contentX, this.height / 2 + 100, 0xFFFFC27A);
            }
            case "Keybinds" -> {
                drawLine(graphics, "Keybind editor integration is not implemented yet.", contentX, this.height / 2 - 34, 0xFFFFC27A);
                drawLine(graphics, "Existing mod keybinds remain managed by Minecraft", contentX, this.height / 2 - 14, 0xFFB8C7DA);
                drawLine(graphics, "and each mod's own settings screen.", contentX, this.height / 2 + 4, 0xFFB8C7DA);
            }
            case "HUD Editor" -> {
                drawLine(graphics, "NOVEX HUD editor is not implemented yet.", contentX, this.height / 2 - 34, 0xFFFFC27A);
                drawLine(graphics, "Your installed HUD mods continue to work normally.", contentX, this.height / 2 - 14, 0xFFB8C7DA);
            }
            case "Profiles" -> {
                drawLine(graphics, "Local profiles save NOVEX interface preferences.", contentX, this.height / 2 - 42, 0xFFB8C7DA);
                drawLine(graphics, "Profile files: config/novex-interface/profiles", contentX, this.height / 2 - 20, 0xFFB8C7DA);
                drawLine(graphics, "Use Save or Load below to manage local snapshots.", contentX, this.height / 2, 0xFFB8C7DA);
                drawLine(graphics, "Portable export/import use config/novex-interface/exports.", contentX, this.height / 2 + 20, 0xFFB8C7DA);
            }
            case "Performance" -> {
                drawLine(graphics, "Saved preset: " + NovexSettings.get("performance.preset", "Recommended"), contentX, this.height / 2 - 42, 0xFFE5EAF2);
                drawLine(graphics, "Recommended, Balanced, Maximum FPS, Visual Quality", contentX, this.height / 2 - 20, 0xFFB8C7DA);
                drawLine(graphics, "Preset selection is stored locally; mod-specific", contentX, this.height / 2, 0xFFFFC27A);
                drawLine(graphics, "Sodium/Lithium tuning still needs integration.", contentX, this.height / 2 + 18, 0xFFFFC27A);
            }
        }
        drawCentered(graphics, status, this.width / 2 + 60, this.height / 2 + 45, 0xFF9FE3B0);
    }

    private void drawLine(GuiGraphicsExtractor graphics, String text, int x, int y, int color) {
        graphics.text(this.font, text, x, y, color, false);
    }

    private void drawCentered(GuiGraphicsExtractor graphics, String text, int centerX, int y, int color) {
        graphics.text(this.font, text, centerX - this.font.width(text) / 2, y, color, false);
    }

    @Override
    public void onClose() {
        this.minecraft.gui.setScreen(parent);
    }
}
