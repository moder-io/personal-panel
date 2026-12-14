package io.moder.personalpanel;

import android.app.*;
import android.content.*;
import android.os.*;
import java.util.*;
import java.util.function.Supplier;

final class Metrics {
    private final Panel app;
    private final String missing;

    Metrics(Panel app) {
        this.app = app;
        missing = t("No disponible", "Unavailable");
    }

    private String t(String es, String en) { return app.t(es, en); }

    private void card(Map<String,String> rows, String title, Supplier<String> read) {
        try {
            rows.put(title, read.get());
        } catch (RuntimeException e) {
            rows.put(title, missing);
        }
    }

    private final Deque<Integer> ram = new ArrayDeque<>();
    private boolean pressure;

    private String history(Deque<Integer> samples, int percent) {
        if (samples.size() == 30) samples.removeFirst();
        samples.addLast(percent);
        StringBuilder graph = new StringBuilder();
        for (int n : samples) graph.append("▁▂▃▄▅▆▇█".charAt(Math.min(7, n * 8 / 100)));
        return graph.toString();
    }

    private String usage(long total, long free) {
        if (total <= 0 || free < 0 || free > total) return missing;
        return String.format("%.1f / %.1f GiB  ·  %.0f%%", (total-free)/1073741824.,
            total/1073741824., 100. * (total-free)/total);
    }

    private String memory() {
        ActivityManager.MemoryInfo info = new ActivityManager.MemoryInfo();
        app.getSystemService(ActivityManager.class).getMemoryInfo(info);
        int percent = (int)(100 * (info.totalMem-info.availMem)/info.totalMem);
        pressure = percent >= 90;
        return usage(info.totalMem, info.availMem) + "\n" + history(ram, percent);
    }

    private String swap() {
        long total = -1, free = -1;
        try (java.io.BufferedReader file = new java.io.BufferedReader(new java.io.FileReader("/proc/meminfo"))) {
            String line;
            while ((line = file.readLine()) != null) {
                if (line.startsWith("SwapTotal:")) total = Long.parseLong(line.split("\\s+")[1]);
                if (line.startsWith("SwapFree:")) free = Long.parseLong(line.split("\\s+")[1]);
            }
        } catch (java.io.IOException e) { return missing; }
        return total == 0 ? t("Sin swap", "No swap") : usage(total*1024, free*1024);
    }

    Map<String,String> read() {
        Map<String,String> rows = new LinkedHashMap<>();
        pressure = false;
        card(rows, "RAM", this::memory);
        card(rows, "Swap", this::swap);
        card(rows, t("Almacenamiento interno", "Internal storage"), () -> {
            StatFs fs = new StatFs(app.getFilesDir().getPath());
            return usage(fs.getTotalBytes(), fs.getAvailableBytes());
        });
        card(rows, t("Sistema", "System"), () -> Build.MANUFACTURER + "  ·  Android " + Build.VERSION.RELEASE);
        return rows;
    }
}
