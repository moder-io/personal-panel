package io.moder.personalpanel;

import android.app.*;
import android.hardware.*;
import android.content.*;
import android.os.*;
import java.util.*;
import java.util.function.Supplier;

final class Metrics implements SensorEventListener {
    private final Panel app;
    private final String missing;

    private final Options options;
    private final Map<Tile,float[]> graphs = new EnumMap<>(Tile.class);

    Metrics(Panel app, Options options) {
        this.options = options;
        this.app = app;
        manager = app.getSystemService(SensorManager.class);
        for (int type : new int[]{Sensor.TYPE_LIGHT, Sensor.TYPE_AMBIENT_TEMPERATURE,
                Sensor.TYPE_PRESSURE, Sensor.TYPE_RELATIVE_HUMIDITY}) {
            Sensor sensor = manager.getDefaultSensor(type);
            if (sensor != null) manager.registerListener(this, sensor, 1000000);
        }
        missing = t("No disponible", "Unavailable");
    }

    private String t(String es, String en) { return options.spanish ? es : en; }

    private void card(Map<Tile,String> rows, Tile title, Supplier<String> read) {
        try {
            rows.put(title, read.get());
        } catch (RuntimeException e) {
            rows.put(title, missing);
        }
    }

    private final Deque<Float> ram = new ArrayDeque<>();

    private void history(Tile tile, Deque<Float> samples, float percent) {
        if (samples.size() == 30) samples.removeFirst();
        samples.addLast(Math.min(100, Math.max(0, percent)));
        float[] data = new float[samples.size()];
        int i = 0;
        for (float n : samples) data[i++] = n;
        graphs.put(tile, data);
    }

    private String usage(long total, long free) {
        if (total <= 0 || free < 0 || free > total) return missing;
        return String.format("%.1f / %.1f GiB  ·  %.0f%%", (total-free)/1073741824.,
            total/1073741824., 100. * (total-free)/total);
    }

    private String memory() {
        ActivityManager.MemoryInfo info = new ActivityManager.MemoryInfo();
        app.getSystemService(ActivityManager.class).getMemoryInfo(info);
        if (info.totalMem <= 0 || info.availMem < 0 || info.availMem > info.totalMem) return missing;
        float percent = 100f * (info.totalMem-info.availMem)/info.totalMem;

        history(Tile.RAM, ram, percent);
        return usage(info.totalMem, info.availMem);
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

    private final Deque<Float> cpuSamples = new ArrayDeque<>();
    private long previousTime, previousCpu;
    private String cpu() {
        long now = SystemClock.uptimeMillis(), cpu = android.os.Process.getElapsedCpuTime();
        int cores = Runtime.getRuntime().availableProcessors();
        String result = cores + t(" núcleos disponibles", " available cores");
        if (previousTime > 0 && now > previousTime) {
            double load = 100. * (cpu-previousCpu)/(now-previousTime)/cores;
            result += String.format("  ·  %.1f%%", load);
            history(Tile.CPU, cpuSamples, (float)load);
        }
        previousTime = now;
        previousCpu = cpu;
        return result;
    }

    private String system() {
        long minutes = SystemClock.elapsedRealtime() / 60000;
        return Build.MANUFACTURER + " " + Build.MODEL + "  ·  Android " + Build.VERSION.RELEASE
            + "  ·  API " + Build.VERSION.SDK_INT
            + "\n" + Build.SUPPORTED_ABIS[0] + "  ·  Linux " + System.getProperty("os.version")
            + "\n" + t("Encendido", "Uptime") + String.format("  %d h %02d min", minutes/60, minutes%60)
            + "\n" + t("Parche de seguridad", "Security patch") + "  " + Build.VERSION.SECURITY_PATCH;
    }

    private String renderer;
    private String gpu() {
        if (renderer == null) renderer = Graphics.renderer();
        String version = app.getSystemService(ActivityManager.class)
            .getDeviceConfigurationInfo().getGlEsVersion();
        String model = Build.VERSION.SDK_INT >= 31 ? Build.SOC_MODEL : Build.HARDWARE;
        return renderer + "SoC / HW  ·  " + model + "\nOpenGL ES " + version
            + "\n" + t("Uso y VRAM", "Load and VRAM") + "  ·  " + missing;
    }

    private long rx, tx, last;
    private String rate(long count, long old, long ms) {
        if (ms <= 0 && count >= 0) return t("Midiendo…", "Measuring…");
        if (ms <= 0 || count < 0 || old < 0 || count < old) return missing;
        if (options.enabled("bits", false))
            return String.format("%.2f Mb/s", (count-old)*.008/ms);
        return String.format("%.1f KiB/s", (count-old)*1000.0/ms/1024);
    }

    private String network() {
        long now = SystemClock.elapsedRealtime();
        long received = android.net.TrafficStats.getTotalRxBytes();
        long sent = android.net.TrafficStats.getTotalTxBytes();
        long ms = last == 0 ? 0 : now-last;
        String result = "↓ " + rate(received, rx, ms) + "   ↑ " + rate(sent, tx, ms);
        last = now;
        rx = received;
        tx = sent;
        return result;
    }

    private final SensorManager manager;
    private final Map<Integer,String> sensors = new java.util.concurrent.ConcurrentSkipListMap<>();
    private boolean low;
    private String temperature;

    public void onSensorChanged(SensorEvent event) {
        int type = event.sensor.getType();
        if (!Float.isFinite(event.values[0]) || Math.abs(event.values[0]) > (type == Sensor.TYPE_PRESSURE ? 1500f : event.sensor.getMaximumRange())) {
            sensors.remove(type);
            return;
        }
        String unit;
        switch (type) {
            case Sensor.TYPE_LIGHT: unit = "lx"; break;
            case Sensor.TYPE_AMBIENT_TEMPERATURE: unit = "°C"; break;
            case Sensor.TYPE_PRESSURE: unit = "hPa"; break;
            default: unit = "%";
        }
        sensors.put(type, event.sensor.getName() + String.format("  %.1f ", event.values[0]) + unit);
    }

    public void onAccuracyChanged(Sensor sensor, int accuracy) {}
    void close() { manager.unregisterListener(this); }

    private String battery() {
        Intent b = app.registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        if (b == null || !b.getBooleanExtra(BatteryManager.EXTRA_PRESENT, true)) return missing;
        if (b.hasExtra(BatteryManager.EXTRA_TEMPERATURE))
            temperature = t("Batería", "Battery") + "  " + b.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0)/10. + " °C";
        int scale = b.getIntExtra(BatteryManager.EXTRA_SCALE, 0);
        int level = b.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
        if (scale <= 0 || level < 0) return missing;
        int percent = 100 * level / scale;
        graphs.put(Tile.BATTERY, new float[]{percent});
        String status;
        switch (b.getIntExtra(BatteryManager.EXTRA_STATUS, -1)) {
            case BatteryManager.BATTERY_STATUS_DISCHARGING:
                low = percent <= options.number("battery", 15);
                status = t("Descargando", "Discharging"); break;
            case BatteryManager.BATTERY_STATUS_CHARGING: status = t("Cargando", "Charging"); break;
            case BatteryManager.BATTERY_STATUS_FULL: status = t("Completa", "Full"); break;
            case BatteryManager.BATTERY_STATUS_NOT_CHARGING: status = t("Sin cargar", "Not charging"); break;
            default: status = missing;
        }
        return percent + "%  ·  " + status;
    }

    private String alerts(Sample sample) {
        List<String> active = new ArrayList<>();
        if (sample.above(Tile.RAM, options.number("ram", 90)))
            active.add(t("RAM alta", "High RAM"));
        if (sample.above(Tile.STORAGE, options.number("storageLimit", 90)))
            active.add(t("Poco espacio libre", "Low storage"));
        if (low) active.add(t("Batería baja", "Low battery"));
        sample.warning = !active.isEmpty();
        if (sample.warning) return String.join(" · ", active);
        return sample.levels.keySet().containsAll(Arrays.asList(Tile.RAM, Tile.STORAGE, Tile.BATTERY))
            ? t("Sin alertas", "No alerts") : t("Datos incompletos", "Incomplete data");
    }

    static final class Sample {
        boolean warning;

        boolean above(Tile tile, int limit) {
            float[] values = levels.get(tile);
            return values != null && values[values.length - 1] >= limit;
        }

        final long time = System.currentTimeMillis();
        final Map<Tile,String> rows = new EnumMap<>(Tile.class);
        final Map<Tile,float[]> levels = new EnumMap<>(Tile.class);
    }

    Sample read() {
        Sample sample = new Sample();
        Map<Tile,String> rows = sample.rows;
        graphs.clear();

        card(rows, Tile.RAM, this::memory);
        card(rows, Tile.SWAP, this::swap);
        card(rows, Tile.STORAGE, () -> {
            StatFs fs = new StatFs(app.getFilesDir().getPath());
            if (fs.getTotalBytes() > 0) graphs.put(Tile.STORAGE, new float[]{
                100f * (1 - (float)fs.getAvailableBytes()/fs.getTotalBytes())});
            return usage(fs.getTotalBytes(), fs.getAvailableBytes());
        });
        card(rows, Tile.CPU, this::cpu);
        card(rows, Tile.GPU, this::gpu);
        card(rows, Tile.NETWORK, this::network);
        low = false;
        temperature = null;
        card(rows, Tile.BATTERY, this::battery);
        card(rows, Tile.SENSORS, () -> {
            List<String> readings = new ArrayList<>(sensors.values());
            if (temperature != null) readings.add(temperature);
            return readings.isEmpty() ? missing : String.join("\n", readings);
        });

        card(rows, Tile.SYSTEM, this::system);
        card(rows, Tile.DISPLAY, () -> {
            android.util.DisplayMetrics display = app.getResources().getDisplayMetrics();
            return display.widthPixels + " × " + display.heightPixels + " px  ·  "
                + display.densityDpi + " dpi";
        });
        sample.levels.putAll(graphs);
        rows.put(Tile.ALERTS, alerts(sample));
        return sample;
    }
}
