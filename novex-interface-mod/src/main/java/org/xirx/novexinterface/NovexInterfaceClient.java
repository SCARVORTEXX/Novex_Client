package org.xirx.novexinterface;

import net.fabricmc.api.ClientModInitializer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class NovexInterfaceClient implements ClientModInitializer {
    public static final String MOD_ID = "novex_interface";
    public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

    @Override
    public void onInitializeClient() {
        LOGGER.info("NOVEX Interface initialized.");
    }
}
