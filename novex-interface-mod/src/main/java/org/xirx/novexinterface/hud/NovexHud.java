package org.xirx.novexinterface.hud;

import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.client.rendering.v1.hud.VanillaHudElements;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.resources.Identifier;
import org.xirx.novexinterface.NovexInterfaceClient;
import org.xirx.novexinterface.config.NovexSettings;

/** Renders only the NOVEX-owned HUD marker; it does not replace other HUD mods. */
public final class NovexHud {
    private NovexHud() {}

    public static void register() {
        HudElementRegistry.attachElementBefore(
                VanillaHudElements.CHAT,
                Identifier.fromNamespaceAndPath(NovexInterfaceClient.MOD_ID, "novex_hud"),
                NovexHud::extract
        );
    }

    private static void extract(GuiGraphicsExtractor graphics, DeltaTracker tickCounter) {
        if (!Boolean.parseBoolean(NovexSettings.get("hud.enabled", "true"))) return;
        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || minecraft.options.hideGui) return;

        int x = parseInt("hud.x", 8);
        int y = parseInt("hud.y", 8);
        String label = "NOVEX";
        int width = minecraft.font.width(label) + 16;
        graphics.fill(x, y, x + width, y + 18, 0xA91B2230);
        graphics.fill(x, y, x + 2, y + 18, 0xFF8DB7FF);
        graphics.text(minecraft.font, label, x + 8, y + 5, 0xFFFFFFFF, false);
    }

    private static int parseInt(String key, int fallback) {
        try { return Integer.parseInt(NovexSettings.get(key, Integer.toString(fallback))); }
        catch (NumberFormatException ignored) { return fallback; }
    }
}
