package org.xirx.novexinterface;

import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.xirx.novexinterface.config.NovexSettings;
import org.xirx.novexinterface.hud.NovexHud;
import org.xirx.novexinterface.screen.NovexControlScreen;

public final class NovexInterfaceClient implements ClientModInitializer {
    public static final String MOD_ID = "novex_interface";
    public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);
    private static final KeyMapping.Category CATEGORY = KeyMapping.Category.register(
            Identifier.fromNamespaceAndPath(MOD_ID, "main"));
    private static KeyMapping openMenuKey;

    @Override
    public void onInitializeClient() {
        NovexSettings.load();
        openMenuKey = KeyMappingHelper.registerKeyMapping(new KeyMapping(
                "key.novex_interface.open_menu",
                InputConstants.Type.KEYBOARD,
                InputConstants.KEY_N,
                CATEGORY
        ));
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (openMenuKey.consumeClick()) {
                if (client.player != null) {
                    client.gui.setScreen(new NovexControlScreen(client.gui.screen()));
                } else {
                    client.gui.setScreen(new NovexControlScreen(client.gui.screen()));
                }
            }
        });
        NovexHud.register();
        LOGGER.info("NOVEX Interface initialized. Press N to open the NOVEX control centre.");
    }
}
