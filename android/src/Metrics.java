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

    Map<String,String> read() {
        Map<String,String> rows = new LinkedHashMap<>();
        card(rows, t("Sistema", "System"), () -> Build.MANUFACTURER + "  ·  Android " + Build.VERSION.RELEASE);
        return rows;
    }
}
