package io.moder.personalpanel;

import android.app.Activity;
import android.content.res.ColorStateList;
import android.graphics.*;
import android.graphics.drawable.RippleDrawable;
import android.graphics.drawable.GradientDrawable;
import android.os.*;
import android.view.*;
import android.widget.*;
import java.util.*;
import java.util.concurrent.*;

public class Panel extends Activity {
    private final ScheduledExecutorService worker = Executors.newSingleThreadScheduledExecutor();
    private final Map<Tile,TextView> values = new EnumMap<>(Tile.class);
    private final Map<Tile,Trend> charts = new EnumMap<>(Tile.class);
    private final Map<Tile,Gauge> gauges = new EnumMap<>(Tile.class);
    private final Map<Tile,TextView> stats = new EnumMap<>(Tile.class);
    private TextView status, warning, control;
    private Tile focus;
    private int overviewOffset;
    private Metrics metrics;
    private Metrics.Sample latest;
    private ScheduledFuture<?> timer;
    private Options o;
    private LinearLayout list;
    private ScrollView scroll;
    private View cardSettings;
    private int generation, page;
    private boolean resumed, paused;

    String t(String es, String en) { return o.spanish ? es : en; }
    int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }

    String[] sections() {
        return new String[]{t("Resumen","Overview"), t("Recursos","Resources"),
            t("Energía","Energy"), t("Equipo","Device"), t("Ajustes","Settings")};
    }

    TextView label(LinearLayout parent, String text, int size, int color) {
        TextView v = new TextView(this);
        v.setTextSize(size);
        v.setTextColor(color);
        v.setText(text);
        v.setLineSpacing(dp(2), 1);
        parent.addView(v);
        return v;
    }

    private GradientDrawable shape(int color, int radius) {
        GradientDrawable bg = new GradientDrawable();
        bg.setCornerRadius(dp(radius));
        bg.setColor(color);
        return bg;
    }

    void action(View view, int radius, View.OnClickListener listener) {
        int ripple = (o.accent & 0x00ffffff) | 0x38000000;
        view.setForeground(new RippleDrawable(ColorStateList.valueOf(ripple), null,
            shape(Color.WHITE, radius)));
        view.setFocusable(true);
        view.setOnClickListener(listener);
    }

    LinearLayout card(boolean highlight) {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        int p = dp(o.space);
        card.setPadding(p, p, p, p);
        card.setBackground(shape(highlight ? o.tint : o.surface, 24));
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1, -2);
        params.topMargin = dp(o.space * 3 / 4);
        list.addView(card, params);
        return card;
    }

    public void onCreate(Bundle state) {
        super.onCreate(state);
        o = new Options(this);
        latest = (Metrics.Sample) getLastNonConfigurationInstance();
        paused = latest != null;
        page = state == null ? o.number("start", 0) : state.getInt("page");
        if (state != null) {
            overviewOffset = state.getInt("overviewOffset");
            focus = (Tile) state.getSerializable("focus");
        }
        render(state == null ? 0 : state.getInt("scroll"));
    }

    public Object onRetainNonConfigurationInstance() {
        return paused ? latest : null;
    }

    protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putInt("page", page);
        state.putInt("overviewOffset", overviewOffset);
        state.putSerializable("focus", focus);
        state.putInt("scroll", scroll.getScrollY());
    }

    void changed() {
        o = new Options(this);
        latest = null;
        paused = false;
        render(scroll.getScrollY());
    }

    private void navigate(int next) {
        if (next == page) { scroll.smoothScrollTo(0, 0); return; }
        focus = null;
        if (page == 0) overviewOffset = scroll.getScrollY();
        boolean settings = page == 4 || next == 4;
        page = next;
        render(page == 0 ? overviewOffset : 0);
        if (settings) {
            stop();
            if (page != 4) start();
        }
    }

    private void showMetric(Tile tile) {
        overviewOffset = scroll.getScrollY();
        focus = tile;
        page = tile.page;
        render(0);
        ScrollView current = scroll;
        View target = (View) values.get(tile).getParent();
        current.post(() -> {
            current.scrollTo(0, target.getTop() - dp(12));
            target.announceForAccessibility(tile.title(this));
        });
    }

    public void onBackPressed() {
        if (page != 0) navigate(0);
        else super.onBackPressed();
    }

    private void render(int offset) {
        values.clear();
        gauges.clear();
        stats.clear();
        charts.clear();
        LinearLayout root = new LinearLayout(this);
        android.content.res.Configuration config = getResources().getConfiguration();
        boolean wide = config.screenWidthDp >= 600;
        boolean large = config.fontScale > 1.25f || config.screenWidthDp < 300 * config.fontScale;
        boolean shortRail = wide && config.screenHeightDp < 370;
        root.setOrientation(wide ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        root.setBackgroundColor(o.bg);
        if (Build.VERSION.SDK_INT >= 35) root.setOnApplyWindowInsetsListener((view, insets) -> {
            Insets bars = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom);
            return insets;
        });
        getWindow().setStatusBarColor(o.bg);
        getWindow().setNavigationBarColor(o.surface);
        getWindow().getDecorView().setSystemUiVisibility(o.dark ? 0 :
            View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
        scroll = new ScrollView(this);
        root.addView(scroll, wide ? new LinearLayout.LayoutParams(0, -1, 1)
            : new LinearLayout.LayoutParams(-1, 0, 1));
        list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        int margin = dp(Math.max(16, (config.screenWidthDp - 800) / 2));
        list.setPadding(margin, dp(18), margin, dp(24));
        scroll.addView(list);
        String[] names = sections();
        label(list, "PERSONAL PANEL", 12, o.accent).setLetterSpacing(.15f);
        LinearLayout heading = new LinearLayout(this);
        heading.setGravity(Gravity.CENTER_VERTICAL);
        if (large) heading.setOrientation(LinearLayout.VERTICAL);
        list.addView(heading);
        TextView title = label(heading, names[page], 32, o.ink);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        if (!large) title.setLayoutParams(new LinearLayout.LayoutParams(0, -2, 1));
        if (Build.VERSION.SDK_INT >= 28) title.setAccessibilityHeading(true);
        cardSettings = null;
        if (page == 4) cardSettings = new Settings(this, o).render();
        else {
            control = label(heading, paused ? t("Reanudar","Resume") : t("Pausar","Pause"), 15, o.accent);
            control.setEnabled(latest != null);
            control.setPadding(dp(14), 0, dp(14), 0);
            control.setGravity(Gravity.CENTER);
            control.setMinHeight(dp(48));
            control.setBackground(shape(paused ? o.accent : o.tint, 24));
            control.setTextColor(paused ? o.bg : o.accent);
            control.setTypeface(Typeface.DEFAULT_BOLD);
            action(control, 24, v -> {
                if (latest == null) return;
                paused = !paused;
                if (paused) stop(); else start();
                render(scroll.getScrollY());
            });
            status = label(list, t("Midiendo…", "Measuring…"), 13, o.muted);
            GradientDrawable marker = shape(paused ? o.muted : o.accent, 4);
            marker.setBounds(0, 0, dp(8), dp(8));
            status.setCompoundDrawables(marker, null, null, null);
            status.setCompoundDrawablePadding(dp(6));
            warning = null;
            if (page == 0) {
                warning = label(list, "", 16, o.dark ? 0xffffdfab : 0xff663700);
                ((LinearLayout.LayoutParams) warning.getLayoutParams()).topMargin = dp(10);
                warning.setBackground(shape(o.dark ? 0xff513412 : 0xffffe8c3, 16));
                warning.setPadding(dp(16), dp(10), dp(16), dp(10));
                warning.setGravity(Gravity.CENTER_VERTICAL);
                warning.setMinHeight(dp(48));
                warning.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
                warning.setVisibility(View.GONE);
                action(warning, 16, v -> showMetric(Tile.ALERTS));
                if (o.enabled("gauges", true)) overview();
                favoritesHeader(large);
                for (Tile tile : o.home()) tile(tile);
                if (values.isEmpty()) label(card(true), t("Elige tarjetas en Ajustes.",
                    "Choose cards in Settings."), 17, o.ink).setOnClickListener(v -> editFavorites());
            } else for (Tile tile : Tile.values()) if (tile.page == page) tile(tile);
            if (latest != null) display(latest);
        }
        LinearLayout nav = new LinearLayout(this);
        nav.setBackgroundColor(o.surface);
        nav.setPadding(dp(3), dp(6), dp(3), dp(6));
        if (wide) {
            nav.setOrientation(LinearLayout.VERTICAL);
            ScrollView rail = new ScrollView(this);
            rail.setBackgroundColor(o.surface);
            rail.addView(nav);
            root.addView(rail, 0, new LinearLayout.LayoutParams(dp(shortRail ? 72 : large ? 124 : 100), -1));
        } else root.addView(nav);
        for (int i = 0; i < names.length; i++) {
            final int target = i;
            TextView tab = label(nav, names[i], 12, i == page ? o.accent : o.muted);
            tab.setLayoutParams(wide ? new LinearLayout.LayoutParams(-1, -2)
                : new LinearLayout.LayoutParams(0, -2, 1));
            tab.setContentDescription(names[i]);
            if (shortRail || (!wide && config.screenWidthDp < 310 * config.fontScale)) {
                tab.setText("");
                tab.setTooltipText(names[i]);
                tab.setHeight(dp(shortRail ? 50 : 58));
                tab.setPadding(0, dp(shortRail ? 13 : 17), 0, 0);
            }
            tab.setMinHeight(dp(shortRail ? 50 : 58));
            tab.setCompoundDrawables(null, new NavIcon(this, i, tab.getCurrentTextColor()), null, null);
            tab.setCompoundDrawablePadding(tab.length() == 0 ? 0 : dp(3));
            tab.setGravity(Gravity.CENTER);
            tab.setSelected(i == page);
            if (i == page) {
                tab.setBackground(shape(o.tint, 18));
                tab.setTypeface(Typeface.DEFAULT_BOLD);
            }
            if (wide && i == page) tab.post(() -> tab.requestRectangleOnScreen(
                new Rect(0, 0, tab.getWidth(), tab.getHeight()), true));
            action(tab, 18, v -> navigate(target));
        }
        setContentView(root);
        ScrollView current = scroll;
        current.post(() -> current.scrollTo(0, offset));
    }

    private void editFavorites() {
        navigate(4);
        ScrollView current = scroll;
        View section = cardSettings;
        current.post(() -> {
            current.scrollTo(0, section.getTop() - dp(12));
            section.announceForAccessibility(t("Tarjetas del resumen", "Overview cards"));
        });
    }

    private void favoritesHeader(boolean large) {
        LinearLayout row = new LinearLayout(this);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(6), 0, 0);
        if (large) row.setOrientation(LinearLayout.VERTICAL);
        list.addView(row);
        TextView title = label(row, t("Mis tarjetas", "My cards"), 20, o.ink);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        if (!large) title.setLayoutParams(new LinearLayout.LayoutParams(0, -2, 1));
        if (Build.VERSION.SDK_INT >= 28) title.setAccessibilityHeading(true);
        TextView edit = label(row, t("Editar", "Edit"), 15, o.accent);
        edit.setTypeface(Typeface.DEFAULT_BOLD);
        edit.setMinHeight(dp(48));
        edit.setMinWidth(dp(64));
        edit.setGravity(Gravity.CENTER);
        action(edit, 16, v -> editFavorites());
    }

    private void overview() {
        LinearLayout row = card(true);
        int base = o.dark ? o.tint : o.accent;
        GradientDrawable background = new GradientDrawable(GradientDrawable.Orientation.TL_BR,
            new int[]{base, Color.rgb(Color.red(base)*2/3, Color.green(base)*2/3, Color.blue(base)*2/3)});
        background.setCornerRadius(dp(26));
        row.setBackground(background);
        android.content.res.Configuration config = getResources().getConfiguration();
        boolean stacked = config.fontScale > 1.25f || config.screenWidthDp < 300 * config.fontScale;
        row.setOrientation(stacked ? LinearLayout.VERTICAL : LinearLayout.HORIZONTAL);
        for (Tile tile : new Tile[]{Tile.RAM, Tile.STORAGE, Tile.BATTERY}) {
            LinearLayout column = new LinearLayout(this);
            column.setOrientation(stacked ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
            column.setGravity(Gravity.CENTER);
            row.addView(column, stacked ? new LinearLayout.LayoutParams(-1, -2)
                : new LinearLayout.LayoutParams(0, -2, 1));
            String name = tile == Tile.STORAGE ? t("Disco", "Storage") : tile.title(this);
            Gauge gauge = new Gauge(this, name, tile);
            if (stacked) gauge.setMinHeight(dp(100));
            column.addView(gauge, new LinearLayout.LayoutParams(stacked ? dp(110) : -1, -2));
            gauges.put(tile, gauge);
            TextView caption = label(column, name, 14, Color.WHITE);
            caption.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
            caption.setGravity(Gravity.CENTER);
            if (stacked) caption.setLayoutParams(new LinearLayout.LayoutParams(0, -2, 1));
            action(column, 20, v -> showMetric(tile));
        }
    }

    private void tile(Tile tile) {
        LinearLayout card = card(false);
        if (page == 0) {
            LinearLayout.LayoutParams layout = (LinearLayout.LayoutParams) card.getLayoutParams();
            layout.topMargin = values.isEmpty() ? 0 : dp(8);
            int vertical = dp(o.space == 10 ? 8 : 12);
            card.setPadding(dp(o.space), vertical, dp(o.space), vertical);
        }
        if (tile == focus) {
            GradientDrawable outline = shape(o.surface, 24);
            outline.setStroke(dp(2), o.accent);
            card.setBackground(outline);
        }
        LinearLayout heading = new LinearLayout(this);
        heading.setGravity(Gravity.CENTER_VERTICAL);
        card.addView(heading);
        TextView title = label(heading, tile.title(this), page == 0 ? 14 : 16, o.accent);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        title.setLayoutParams(new LinearLayout.LayoutParams(0, -2, 1));
        boolean history = tile == Tile.RAM || tile == Tile.CPU;
        boolean inline = page == 0 && history && getResources().getConfiguration().fontScale <= 1.25f;
        if (page == 0) {
            if (inline && o.enabled("charts", true)) {
                Trend spark = new Trend(this, o, true);
                heading.addView(spark, new LinearLayout.LayoutParams(dp(88), dp(24)));
                charts.put(tile, spark);
            }
            TextView arrow = label(heading, "›", 20, o.muted);
            arrow.setPadding(dp(12), 0, 0, 0);
            arrow.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
            action(card, 24, v -> showMetric(tile));
        } else {
            TextView pin = label(heading, "", 23, o.accent);
            pin.setGravity(Gravity.CENTER);
            pin.setWidth(dp(48));
            pin.setHeight(dp(48));
            updatePin(tile, pin);
            action(pin, 24, v -> {
                o.toggle(tile.name(), !o.enabled(tile.name(), tile.pinned));
                updatePin(tile, pin);
                pin.announceForAccessibility(pin.isSelected() ? t("Añadida al resumen","Added to overview")
                    : t("Quitada del resumen","Removed from overview"));
            });
        }
        TextView value = label(card, "…", o.space == 10 ? 16 : 18, o.ink);
        value.setPadding(0, dp(5), 0, 0);
        values.put(tile, value);

        if (inline || !o.enabled("charts", true)) return;
        Trend graph = new Trend(this, o, history);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1,
            dp(history ? 34 : 7));
        params.topMargin = dp(10);
        graph.setVisibility(View.GONE);
        card.addView(graph, params);
        charts.put(tile, graph);
        if (history && page != 0) {
            TextView detail = label(card, "", 13, o.muted);
            detail.setPadding(0, dp(6), 0, 0);
            stats.put(tile, detail);
        }
    }

    private void updatePin(Tile tile, TextView pin) {
        boolean pinned = o.enabled(tile.name(), tile.pinned);
        pin.setSelected(pinned);
        pin.setText(pinned ? "★" : "☆");
        pin.setContentDescription((pinned ? t("Quitar del resumen ", "Unpin ") :
            t("Añadir al resumen ", "Pin ")) + tile.title(this));
    }

    private void display(Metrics.Sample sample) {
        latest = sample;
        control.setEnabled(true);
        if (warning != null) {
            warning.setVisibility(sample.warning ? View.VISIBLE : View.GONE);
            String message = t("Alertas", "Alerts") + "  ·  " + sample.rows.get(Tile.ALERTS) + "   ›";
            if (sample.warning && !message.contentEquals(warning.getText())) warning.setText(message);
        }
        status.setText((paused ? t("En pausa","Paused") : t("Cada ","Every ") + o.interval + " s")
            + "   ·   " + android.text.format.DateFormat.format("HH:mm:ss", sample.time));
        gauges.forEach((tile, gauge) -> gauge.update(sample.levels.get(tile)));
        stats.forEach((tile, label) -> {
            float[] data = sample.levels.get(tile);
            label.setVisibility(data == null ? View.GONE : View.VISIBLE);
            if (data == null) return;
            float sum = 0, peak = 0;
            for (float value : data) {
                sum += value;
                peak = Math.max(peak, value);
            }
            label.setText(String.format(t("Media %.1f%%   ·   Pico %.1f%%   ·   %d/30",
                "Avg %.1f%%   ·   Peak %.1f%%   ·   %d/30"), sum/data.length, peak, data.length));
        });
        values.forEach((tile, body) -> {
            String text = sample.rows.get(tile);
            if (!text.contentEquals(body.getText())) body.setText(text);
        });
        charts.forEach((tile, graph) -> graph.update(sample.levels.get(tile)));
    }

    private void start() {
        if (paused || !resumed || page == 4 || timer != null) return;
        int session = ++generation;
        Metrics source = new Metrics(this, o);
        metrics = source;
        timer = worker.scheduleWithFixedDelay(() -> {
            Metrics.Sample sample = source.read();
            runOnUiThread(() -> { if (session == generation) display(sample); });
        }, 0, o.interval, TimeUnit.SECONDS);
    }

    private void stop() {
        generation++;
        if (timer == null) return;
        timer.cancel(false);
        timer = null;
        metrics.close();
    }

    protected void onResume() { super.onResume(); resumed = true; start(); }
    protected void onPause() { resumed = false; stop(); super.onPause(); }
    protected void onDestroy() { worker.shutdownNow(); super.onDestroy(); }
}
