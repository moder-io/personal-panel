package io.moder.personalpanel;

import android.graphics.*;
import android.view.Gravity;
import android.widget.TextView;

/** Text stays scalable and accessible independently of the decorative arc. */
final class Gauge extends TextView {
    private final Paint stroke = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final int color;
    private final String name;
    private int percent = -1;

    Gauge(Panel panel, String name, Tile tile) {
        super(panel);
        color = tile == Tile.RAM ? 0xff94ffdc : tile == Tile.STORAGE ? 0xffa5ddff : 0xffffdc94;
        this.name = name;
        stroke.setStyle(Paint.Style.STROKE);
        stroke.setStrokeCap(Paint.Cap.ROUND);
        stroke.setStrokeWidth(panel.dp(6));
        setGravity(Gravity.CENTER);
        setTextSize(18);
        setTextColor(Color.WHITE);
        setTypeface(Typeface.DEFAULT_BOLD);
        setMinHeight(panel.dp(80));
        update(null);
    }

    void update(float[] series) {
        int value = series == null || series.length == 0 ? -1 :
            Math.round(series[series.length - 1]);
        if (value == percent && length() > 0) return;
        percent = value;
        setText(value < 0 ? "—" : value + "%");
        setContentDescription(name + " " + getText());
        invalidate();
    }

    protected void onDraw(Canvas canvas) {
        float x = getWidth()/2f, y = getHeight()/2f;
        float r = Math.min(x, y) - stroke.getStrokeWidth();
        if (getPaint().measureText(getText().toString()) + stroke.getStrokeWidth() * 2 > 2 * r) {
            super.onDraw(canvas);
            return;
        }
        stroke.setColor(0x40ffffff);
        canvas.drawArc(x-r, y-r, x+r, y+r, 135, 270, false, stroke);
        stroke.setColor(color);
        if (percent > 0) canvas.drawArc(x-r, y-r, x+r, y+r, 135, 2.7f * percent, false, stroke);
        super.onDraw(canvas);
    }
}
