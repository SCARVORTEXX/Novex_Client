package org.xirx.novexinterface.config;

import net.minecraft.client.Minecraft;
import net.fabricmc.loader.api.FabricLoader;
import net.fabricmc.loader.api.ModContainer;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Properties;

public final class NovexSettings {
    private static final Properties SETTINGS = new Properties();
    private static final Path ROOT = Minecraft.getInstance().gameDirectory.toPath().resolve("config/novex-interface");
    private static final Path SETTINGS_FILE = ROOT.resolve("settings.properties");
    private static final Path PROFILES = ROOT.resolve("profiles");
    private static final Path EXPORTS = ROOT.resolve("exports");

    private NovexSettings() {}

    public static synchronized void load() {
        try {
            Files.createDirectories(PROFILES);
            if (Files.isRegularFile(SETTINGS_FILE)) {
                try (InputStream in = Files.newInputStream(SETTINGS_FILE)) {
                    SETTINGS.load(in);
                }
            }
        } catch (IOException exception) {
            throw new IllegalStateException("Could not load NOVEX settings", exception);
        }
    }

    public static synchronized String get(String key, String fallback) {
        return SETTINGS.getProperty(key, fallback);
    }

    public static synchronized void set(String key, String value) {
        SETTINGS.setProperty(key, value);
        save();
    }

    public static synchronized void save() {
        try {
            Files.createDirectories(ROOT);
            try (OutputStream out = Files.newOutputStream(SETTINGS_FILE)) {
                SETTINGS.store(out, "NOVEX Interface settings");
            }
        } catch (IOException exception) {
            throw new IllegalStateException("Could not save NOVEX settings", exception);
        }
    }

    public static synchronized Path createProfile() throws IOException {
        Files.createDirectories(PROFILES);
        int number = 1;
        Path profile;
        do {
            profile = PROFILES.resolve("Profile-" + number++ + ".properties");
        } while (Files.exists(profile));
        try (OutputStream out = Files.newOutputStream(profile)) {
            SETTINGS.store(out, "NOVEX local profile");
        }
        return profile;
    }

    public static synchronized boolean loadLatestProfile() throws IOException {
        Files.createDirectories(PROFILES);
        try (var files = Files.list(PROFILES)) {
            Path latest = files.filter(path -> path.getFileName().toString().endsWith(".properties"))
                    .max(Comparator.comparingLong(path -> path.toFile().lastModified()))
                    .orElse(null);
            if (latest == null) return false;
            Properties loaded = new Properties();
            try (InputStream in = Files.newInputStream(latest)) {
                loaded.load(in);
            }
            SETTINGS.clear();
            SETTINGS.putAll(loaded);
            save();
            return true;
        }
    }


    public static synchronized Path exportProfile() throws IOException {
        Files.createDirectories(EXPORTS);
        String stamp = java.time.format.DateTimeFormatter.ofPattern("yyyyMMdd-HHmmss")
                .withZone(java.time.ZoneOffset.UTC).format(java.time.Instant.now());
        Path exported = EXPORTS.resolve("NOVEX-" + stamp + ".properties");
        try (OutputStream out = Files.newOutputStream(exported)) {
            SETTINGS.store(out, "NOVEX portable profile export");
        }
        return exported;
    }

    public static synchronized boolean importLatestExport() throws IOException {
        Files.createDirectories(EXPORTS);
        try (var files = Files.list(EXPORTS)) {
            Path latest = files.filter(path -> path.getFileName().toString().endsWith(".properties"))
                    .max(Comparator.comparingLong(path -> path.toFile().lastModified()))
                    .orElse(null);
            if (latest == null) return false;
            Properties imported = new Properties();
            try (InputStream in = Files.newInputStream(latest)) {
                imported.load(in);
            }
            SETTINGS.clear();
            SETTINGS.putAll(imported);
            save();
            return true;
        }
    }

    public static List<String> installedMods() {
        List<String> mods = new ArrayList<>();
        for (ModContainer mod : FabricLoader.getInstance().getAllMods()) {
            String name = mod.getMetadata().getName();
            mods.add((name == null || name.isBlank() ? mod.getMetadata().getId() : name)
                    + "  •  " + mod.getMetadata().getVersion().getFriendlyString());
        }
        mods.sort(String::compareToIgnoreCase);
        return mods;
    }
}
