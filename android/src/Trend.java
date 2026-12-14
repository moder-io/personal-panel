package io.moder.personalpanel;

import android.graphics.*;
import android.view.View;

final class Trend extends View {
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Options style;
    private float[] data = new float[0];

    private final boolean history;

    Trend(Panel app, Options style, boolean history) {
        super(app);
        this.style = style;
        this.history = history;
    }

    void update(float[] values) {
        data = values;
        setVisibility(values == null ? GONE : VISIBLE);
        invalidate();
    }

    protected void onDraw(Canvas canvas) {
        if (data == null || data.length == 0) return;
        float width = getWidth(), height = getHeight();
        paint.setColor(style.accent);
        paint.setAlpha(25);
        canvas.drawRoundRect(0, 0, width, height, history ? 6 : height/2, history ? 6 : height/2, paint);
        paint.setColor(style.accent);
        if (!history) {
            canvas.drawRoundRect(0, 0, width * data[0]/100, height, height/2, height/2, paint);
            return;
        }
        float step = width / 30;
        for (int i = 0; i < data.length; i++) {
            float x = i * step;
            float top = height * (1 - data[i]/100);
            canvas.drawRoundRect(x, Math.min(height - 3, top), x + step * .72f, height, 4, 4, paint);
        }
    }
}
