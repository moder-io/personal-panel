package io.moder.personalpanel;

import android.graphics.*;
import android.graphics.drawable.Drawable;

final class NavIcon extends Drawable {
    private final Paint pen = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final int index;

    NavIcon(Panel panel, int index, int color) {
        this.index = index;
        pen.setStyle(Paint.Style.STROKE);
        pen.setStrokeCap(Paint.Cap.ROUND);
        pen.setStrokeWidth(2);
        pen.setColor(color);
        setBounds(0, 0, panel.dp(24), panel.dp(24));
    }

    public void draw(Canvas c) {
        c.save();
        c.scale(getBounds().width()/24f, getBounds().height()/24f);
        switch (index) {
            case 0:
                for (int x : new int[]{3, 14}) for (int y : new int[]{3, 14})
                    c.drawRoundRect(x,y,x+7,y+7,2,2,pen);
                break;
            case 1:
                c.drawLines(new float[]{4,19,4,12, 10,19,10,4, 16,19,16,8, 21,19,21,15},pen);
                break;
            case 2:
                c.drawRoundRect(2,6,20,18,3,3,pen);
                c.drawLine(23,10,23,14,pen);
                c.drawLine(6,10,6,14,pen);
                c.drawLine(10,10,10,14,pen);
                break;
            case 3:
                c.drawRoundRect(5,2,19,22,3,3,pen);
                c.drawLine(10,18,14,18,pen);
                break;
            case 4:
                for (int y = 5; y <= 19; y += 7) {
                    int x = y == 12 ? 16 : 8;
                    c.drawLine(3,y,x-3,y,pen);
                    c.drawCircle(x,y,2.5f,pen);
                    c.drawLine(x+3,y,21,y,pen);
                }
        }
        c.restore();
    }

    public void setAlpha(int alpha) { pen.setAlpha(alpha); invalidateSelf(); }
    public void setColorFilter(ColorFilter filter) { pen.setColorFilter(filter); invalidateSelf(); }
    public int getOpacity() { return PixelFormat.TRANSLUCENT; }
}
