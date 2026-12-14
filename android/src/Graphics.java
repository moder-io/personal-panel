package io.moder.personalpanel;

import android.opengl.*;
import static android.opengl.EGL14.*;

final class Graphics {
    // Use an offscreen context on the sampling thread, independent of the UI renderer.
    static String renderer() {
        EGLDisplay display = eglGetDisplay(EGL_DEFAULT_DISPLAY);
        if (!eglInitialize(display, null, 0, null, 0)) return "";
        EGLContext context = EGL_NO_CONTEXT;
        EGLSurface surface = EGL_NO_SURFACE;
        try {
            EGLConfig[] configs = new EGLConfig[1];
            int[] attrs = {EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
                EGL_SURFACE_TYPE, EGL_PBUFFER_BIT, EGL_NONE};
            if (!eglChooseConfig(display, attrs, 0, configs, 0, 1, new int[1], 0)
                    || configs[0] == null) return "";
            context = eglCreateContext(display, configs[0], EGL_NO_CONTEXT,
                new int[]{EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE}, 0);
            surface = eglCreatePbufferSurface(display, configs[0],
                new int[]{EGL_WIDTH, 1, EGL_HEIGHT, 1, EGL_NONE}, 0);
            if (context.equals(EGL_NO_CONTEXT) || surface.equals(EGL_NO_SURFACE)
                    || !eglMakeCurrent(display, surface, surface, context)) return "";
            String name = GLES20.glGetString(GLES20.GL_RENDERER);
            return name == null ? "" : name + "\n";
        } finally {
            eglMakeCurrent(display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
            if (!surface.equals(EGL_NO_SURFACE)) eglDestroySurface(display, surface);
            if (!context.equals(EGL_NO_CONTEXT)) eglDestroyContext(display, context);
            eglTerminate(display);
        }
    }
}
