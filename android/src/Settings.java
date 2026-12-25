package io.moder.personalpanel;

import android.app.AlertDialog;
import android.view.*;
import android.widget.*;
import java.util.List;

final class Settings {
    private final Panel app;
    private final Options o;
    private LinearLayout group;

    Settings(Panel app, Options o) {
        this.app = app;
        this.o = o;
    }

    private String t(String es, String en) { return app.t(es, en); }

    private AlertDialog.Builder dialog() {
        return new AlertDialog.Builder(app, o.dark ? android.R.style.Theme_Material_Dialog_Alert
            : android.R.style.Theme_Material_Light_Dialog_Alert);
    }

    private void section(String title) {
        group = app.card(false);
        app.label(group, title, 16, o.accent).setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
    }

    private TextView row(String title) {
        TextView v = app.label(group, title, 16, o.ink);
        v.setMinHeight(app.dp(52));
        v.setGravity(Gravity.CENTER_VERTICAL);
        return v;
    }

    private void choice(String title, String key, int fallback, String[] names, int... values) {
        int selected = 0;
        for (int i = 0; i < values.length; i++) if (values[i] == o.number(key, fallback)) selected = i;
        LinearLayout item = new LinearLayout(app);
        item.setGravity(Gravity.CENTER_VERTICAL);
        item.setPadding(0, app.dp(8), 0, app.dp(8));
        item.setMinimumHeight(app.dp(52));
        group.addView(item);
        LinearLayout details = new LinearLayout(app);
        details.setOrientation(LinearLayout.VERTICAL);
        item.addView(details, new LinearLayout.LayoutParams(0, -2, 1));
        app.label(details, title, 16, o.ink);
        app.label(details, names[selected], 14, o.muted);
        app.label(item, "›", 22, o.accent).setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        final int index = selected;
        item.setOnClickListener(v -> dialog().setTitle(title)
            .setSingleChoiceItems(names, index, (d, which) -> {
                d.dismiss();
                o.save(key, values[which]);
                app.changed();
            }).setNegativeButton(t("Cancelar","Cancel"), null).show());
    }

    private void toggle(String title, String key, boolean fallback, Tile tile) {
        LinearLayout line = new LinearLayout(app);
        line.setGravity(Gravity.CENTER_VERTICAL);
        group.addView(line);
        CheckBox box = new CheckBox(app);
        box.setText(title);
        box.setTextSize(16);
        box.setTextColor(o.ink);
        box.setButtonTintList(android.content.res.ColorStateList.valueOf(o.accent));
        box.setMinHeight(app.dp(50));
        box.setChecked(o.enabled(key, fallback));
        line.addView(box, new LinearLayout.LayoutParams(0, -2, 1));
        box.setOnClickListener(v -> {
            o.toggle(key, box.isChecked());
            app.changed();
        });
        if (tile == null || !box.isChecked()) return;
        List<Tile> items = o.home();
        for (int direction : new int[]{-1, 1}) {
            int target = items.indexOf(tile) + direction;
            TextView arrow = app.label(line, direction < 0 ? "↑" : "↓", 23, o.accent);
            arrow.setGravity(Gravity.CENTER);
            arrow.setWidth(app.dp(48));
            arrow.setHeight(app.dp(48));
            if (target < 0 || target >= items.size()) {
                arrow.setVisibility(View.INVISIBLE);
                continue;
            }
            arrow.setContentDescription((direction < 0 ? t("Subir ", "Move up ") :
                t("Bajar ", "Move down ")) + title);
            arrow.setOnClickListener(v -> {
                o.move(tile, direction);
                app.changed();
            });
        }
    }

    private void palette() {
        String[] names = {t("Menta","Mint"), t("Violeta","Violet"), t("Azul","Blue"),
            t("Coral","Coral"), "Material You"};
        boolean dynamic = android.os.Build.VERSION.SDK_INT >= 31;
        int count = dynamic ? names.length : names.length - 1;
        int selected = o.number("accent", 0);
        if (selected < 0 || selected >= count) selected = 0;
        app.label(group, "Color   ·   " + names[selected], 16, o.ink);
        LinearLayout colors = new LinearLayout(app);
        group.addView(colors);
        for (int i = 0; i < count; i++) {
            final int index = i;
            int color = i == 4 ? Options.systemAccent(app, o.dark) : (o.dark ? Options.NIGHT : Options.DAY)[i];
            TextView swatch = app.label(colors, i == selected ? "✓" : "", 20, o.surface);
            swatch.setSelected(i == selected);
            swatch.setContentDescription(names[i]);
            swatch.setGravity(Gravity.CENTER);
            swatch.setLayoutParams(new LinearLayout.LayoutParams(0, app.dp(52), 1));
            android.graphics.drawable.GradientDrawable dot = new android.graphics.drawable.GradientDrawable();
            dot.setShape(android.graphics.drawable.GradientDrawable.OVAL);
            dot.setColor(color);
            swatch.setBackground(new android.graphics.drawable.InsetDrawable(dot, app.dp(8)));
            swatch.setOnClickListener(v -> {
                o.save("accent", index);
                app.changed();
            });
        }
        if (dynamic) app.label(group, t("El último color usa Material You y sigue al sistema.",
            "The last color uses Material You and follows the system."), 14, o.muted);
    }

    View render() {
        String system = t("Sistema", "System");
        section(t("Apariencia", "Appearance"));
        choice(t("Tema", "Theme"), "theme", 0,
            new String[]{system,t("Oscuro","Dark"),t("Claro","Light")}, 0,1,2);
        palette();
        choice(t("Idioma","Language"), "language", 0, new String[]{system,"Español","English"}, 0,1,2);
        toggle(t("Vista compacta","Compact layout"), "compact", false, null);
        toggle(t("Indicadores rápidos","Quick gauges"), "gauges", true, null);
        toggle(t("Mostrar gráficos","Show charts"), "charts", true, null);

        section(t("Mediciones", "Monitoring"));
        choice(t("Intervalo","Interval"), "interval", 2, new String[]{"1 s","2 s","5 s","10 s","30 s"}, 1,2,5,10,30);
        toggle(t("Red en Mb/s en vez de KiB/s","Network in Mb/s instead of KiB/s"), "bits", false, null);
        choice(t("RAM alta","High RAM"), "ram", 90, new String[]{"70%","80%","85%","90%","95%"}, 70,80,85,90,95);
        choice(t("Espacio ocupado","Storage used"), "storageLimit", 90,
            new String[]{"70%","80%","85%","90%","95%"}, 70,80,85,90,95);
        choice(t("Batería baja","Low battery"), "battery", 15, new String[]{"5%","10%","15%","20%","30%"}, 5,10,15,20,30);

        section(t("Pantalla de inicio","Start screen"));
        choice(t("Abrir en","Open on"), "start", 0, java.util.Arrays.copyOf(app.sections(), 4), 0,1,2,3);
        section(t("Tarjetas del resumen","Overview cards"));
        View cards = group;
        app.label(group, t("Marca las que quieras ver y usa las flechas para ordenarlas.",
            "Select cards and use the arrows to reorder them."), 14, o.muted);
        List<Tile> items = o.home();
        for (Tile tile : Tile.values()) if (!items.contains(tile)) items.add(tile);
        for (Tile tile : items) toggle(tile.title(app), tile.name(), tile.pinned, tile);

        section("Personal Panel");
        String reset = t("Restablecer ajustes","Reset settings");
        row(reset).setOnClickListener(v -> dialog().setTitle(reset)
            .setMessage(t("Se perderá tu personalización.", "Your customizations will be lost."))
            .setNegativeButton(t("Cancelar","Cancel"), null)
            .setPositiveButton(reset, (d, which) -> { o.reset(); app.changed(); }).show());
        return cards;
    }
}
