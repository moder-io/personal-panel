package io.moder.personalpanel;

import android.content.*;
import android.content.res.Configuration;
import java.util.*;

final class Options {
    private final SharedPreferences prefs;
    final boolean dark, spanish;
    final int bg, surface, ink, muted, accent, tint, space, interval;
    static final int[] NIGHT = {0xff8ce5bf, 0xffc7adff, 0xff94cdff, 0xffffbb91};
    static final int[] DAY = {0xff096447, 0xff6542a9, 0xff165d9f, 0xff98400e};

    Options(Context context) {
        prefs = context.getSharedPreferences("panel", Context.MODE_PRIVATE);
        Configuration config = context.getResources().getConfiguration();
        dark = number("theme", 0) == 1 || (number("theme", 0) == 0 &&
            (config.uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES);
        spanish = number("language", 0) == 1 || (number("language", 0) == 0 &&
            config.getLocales().get(0).getLanguage().equals("es"));
        int palette = number("accent", 0);
        if (palette == 4 && android.os.Build.VERSION.SDK_INT >= 31) {
            bg = context.getColor(dark ? android.R.color.system_neutral1_900 : android.R.color.system_neutral1_50);
            surface = context.getColor(dark ? android.R.color.system_neutral2_800 : android.R.color.system_neutral1_0);
            ink = context.getColor(dark ? android.R.color.system_neutral1_50 : android.R.color.system_neutral1_900);
            muted = context.getColor(dark ? android.R.color.system_neutral2_200 : android.R.color.system_neutral2_700);
            accent = systemAccent(context, dark);
        } else {
            bg = dark ? 0xff101416 : 0xfff1f4f6;
            surface = dark ? 0xff1c2226 : 0xffffffff;
            ink = dark ? 0xfff4f7fa : 0xff17212b;
            muted = dark ? 0xffb5c1ca : 0xff505e69;
            accent = (dark ? NIGHT : DAY)[palette >= 0 && palette < DAY.length ? palette : 0];
        }
        tint = android.graphics.Color.rgb(
            mix(accent >> 16, surface >> 16), mix(accent >> 8, surface >> 8), mix(accent, surface));
        space = enabled("compact", false) ? 10 : 16;
        interval = number("interval", 2);
    }

    static int systemAccent(Context context, boolean dark) {
        return context.getColor(dark ? android.R.color.system_accent1_100 : android.R.color.system_accent1_700);
    }

    private int mix(int a, int b) { return ((a & 255) + 6 * (b & 255)) / 7; }
    int number(String key, int fallback) { return prefs.getInt(key, fallback); }
    boolean enabled(String key, boolean fallback) { return prefs.getBoolean(key, fallback); }
    void save(String key, int value) { prefs.edit().putInt(key, value).apply(); }
    void toggle(String key, boolean value) { prefs.edit().putBoolean(key, value).apply(); }
    void reset() { prefs.edit().clear().apply(); }

    List<Tile> home() {
        List<Tile> items = new ArrayList<>();
        for (String id : prefs.getString("order", "").split(",")) {
            for (Tile tile : Tile.values()) if (tile.name().equals(id)) items.add(tile);
        }
        for (Tile tile : Tile.values()) if (!items.contains(tile)) items.add(tile);
        items.removeIf(tile -> !enabled(tile.name(), tile.pinned));
        return items;
    }

    void move(Tile tile, int direction) {
        List<Tile> items = home();
        int from = items.indexOf(tile), to = from + direction;
        if (from < 0 || to < 0 || to >= items.size()) return;
        Collections.swap(items, from, to);
        prefs.edit().putString("order", android.text.TextUtils.join(",", items)).apply();
    }
}
