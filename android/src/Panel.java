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
    private Metrics metrics;
    private ScheduledFuture<?> timer;
    private LinearLayout list;
    private final Map<String, TextView> values = new LinkedHashMap<>();
    private int generation;

    String t(String es, String en) {
        return Locale.getDefault().getLanguage().equals("es") ? es : en;
    }

    int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }

    TextView label(LinearLayout parent, String text, int size, int color) {
        TextView v = new TextView(this);
        v.setTextSize(size);
        v.setTextColor(color);
        v.setText(text);
        v.setLineSpacing(dp(2), 1);
        parent.addView(v);
        return v;
    }

    public void onCreate(Bundle state) {
        super.onCreate(state);
        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(0xff11111b);
        if (Build.VERSION.SDK_INT >= 35) scroll.setOnApplyWindowInsetsListener((view, insets) -> {
            android.graphics.Insets bars = insets.getInsets(WindowInsets.Type.systemBars()
                | WindowInsets.Type.displayCutout());
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom);
            return insets;
        });
        list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        list.setPadding(dp(16), dp(18), dp(16), dp(24));
        scroll.addView(list);
        label(list, "Personal Panel", 29, 0xfffaf4ff).setTypeface(Typeface.DEFAULT_BOLD);
        label(list, Build.MODEL + "   •   " + t("Cada 2 s", "Every 2 s"), 15, 0xffb0acc5);
        setContentView(scroll);
    }

    private void show(String name, String value) {
        TextView body = values.get(name);
        if (body == null) {
            LinearLayout card = new LinearLayout(this);
            card.setOrientation(LinearLayout.VERTICAL);
            card.setPadding(dp(16), dp(14), dp(16), dp(14));
            GradientDrawable bg = new GradientDrawable();
            bg.setCornerRadius(dp(18));
            bg.setColor(values.isEmpty() ? 0xff392966 : 0xff1b1b2a);
            card.setBackground(bg);
            LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1, -2);
            params.topMargin = dp(12);
            list.addView(card, params);
            label(card, name, 15, 0xffd5bcff).setTypeface(Typeface.DEFAULT_BOLD);
            body = label(card, "", 18, 0xfff5f2ff);
            body.setPadding(0, dp(5), 0, 0);
            values.put(name, body);
        }
        if (!value.contentEquals(body.getText())) body.setText(value);
    }

    protected void onResume() {
        super.onResume();
        int session = ++generation;
        metrics = new Metrics(this);
        timer = worker.scheduleWithFixedDelay(() -> {
            Map<String,String> rows = metrics.read();
            runOnUiThread(() -> {
                if (session == generation) rows.forEach(this::show);
            });
        }, 0, 2, TimeUnit.SECONDS);
    }

    protected void onPause() {
        generation++;
        timer.cancel(false);
        metrics.close();
        super.onPause();
    }

    protected void onDestroy() {
        worker.shutdownNow();
        super.onDestroy();
    }
}
