package io.moder.personalpanel;

import android.app.Activity;
import android.graphics.*;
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
    private Metrics metrics;
    private Metrics.Sample latest;
    private ScheduledFuture<?> timer;
    private Options o;
    private LinearLayout list;
    private ScrollView scroll;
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

    LinearLayout card(boolean highlight) {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        int p = dp(o.space);
        card.setPadding(p, p, p, p);
        card.setBackground(shape(highlight ? o.tint : o.surface, 18));
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1, -2);
        params.topMargin = dp(o.space * 3 / 4);
        list.addView(card, params);
        return card;
    }

    public void onCreate(Bundle state) {
        super.onCreate(state);
        o = new Options(this);
        page = state == null ? o.number("start", 0) : state.getInt("page");
        render(state == null ? 0 : state.getInt("scroll"));
    }

    protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putInt("page", page);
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
        boolean settings = page == 4 || next == 4;
        page = next;
        render(0);
        if (settings) {
            stop();
            if (page != 4) start();
        }
    }

    public void onBackPressed() {
        if (page != 0) navigate(0);
        else super.onBackPressed();
    }

    private void render(int offset) {
        values.clear();
        charts.clear();
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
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
        root.addView(scroll, new LinearLayout.LayoutParams(-1, 0, 1));
        list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        list.setPadding(dp(16), dp(18), dp(16), dp(24));
        scroll.addView(list);
        String[] names = sections();
        label(list, "PERSONAL PANEL", 12, o.accent).setLetterSpacing(.15f);
        LinearLayout heading = new LinearLayout(this);
        heading.setGravity(Gravity.CENTER_VERTICAL);
        list.addView(heading);
        TextView title = label(heading, names[page], 28, o.ink);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        title.setLayoutParams(new LinearLayout.LayoutParams(0, -2, 1));
        if (page == 4) new Settings(this, o).render();
        else {
            TextView control = label(heading, paused ? t("Reanudar","Resume") : t("Pausar","Pause"), 15, o.accent);
            control.setPadding(dp(14), 0, dp(14), 0);
            control.setGravity(Gravity.CENTER);
            control.setMinHeight(dp(48));
            control.setBackground(shape(o.tint, 24));
            control.setOnClickListener(v -> {
                paused = !paused;
                if (paused) stop(); else start();
                render(0);
            });
            label(list, Build.MODEL + "  ·  " + (paused ? t("En pausa","Paused") :
                t("Cada ","Every ") + o.interval + " s"), 14, o.muted);
            if (page == 0) {
                for (Tile tile : o.home()) tile(tile);
                if (values.isEmpty()) label(card(true), t("Elige tarjetas en Ajustes.",
                    "Choose cards in Settings."), 17, o.ink).setOnClickListener(v -> navigate(4));
            } else for (Tile tile : Tile.values()) if (tile.page == page) tile(tile);
            if (latest != null) display(latest);
        }
        LinearLayout nav = new LinearLayout(this);
        nav.setBackgroundColor(o.surface);
        nav.setPadding(dp(3), dp(6), dp(3), dp(6));
        root.addView(nav);
        for (int i = 0; i < names.length; i++) {
            final int target = i;
            TextView tab = label(nav, names[i], 12, i == page ? o.accent : o.muted);
            tab.setLayoutParams(new LinearLayout.LayoutParams(0, -2, 1));
            tab.setMinHeight(dp(50));
            tab.setGravity(Gravity.CENTER);
            tab.setSelected(i == page);
            if (i == page) {
                tab.setBackground(shape(o.tint, 18));
                tab.setTypeface(Typeface.DEFAULT_BOLD);
            }
            tab.setOnClickListener(v -> navigate(target));
        }
        setContentView(root);
        ScrollView current = scroll;
        current.post(() -> current.scrollTo(0, offset));
    }

    private void tile(Tile tile) {
        LinearLayout card = card(values.isEmpty());
        label(card, tile.title(this), 15, o.accent).setTypeface(Typeface.DEFAULT_BOLD);
        TextView value = label(card, "…", o.space == 10 ? 16 : 18, o.ink);
        value.setPadding(0, dp(5), 0, 0);
        values.put(tile, value);
        if (page == 0) card.setOnClickListener(v -> navigate(tile.page));
        if (!o.enabled("charts", true)) return;
        boolean history = tile == Tile.RAM || tile == Tile.CPU;
        Trend graph = new Trend(this, o, history);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1,
            dp(history ? 34 : 7));
        params.topMargin = dp(10);
        graph.setVisibility(View.GONE);
        card.addView(graph, params);
        charts.put(tile, graph);
    }

    private void display(Metrics.Sample sample) {
        latest = sample;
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
