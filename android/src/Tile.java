package io.moder.personalpanel;

enum Tile {
    RAM(1, "RAM", "RAM", true),
    CPU(1, "CPU de la app", "App CPU", true),
    STORAGE(1, "Almacenamiento interno", "Internal storage", true),
    SWAP(1, "Swap", "Swap", false),
    NETWORK(1, "Red del dispositivo", "Device network", true),
    BATTERY(2, "Batería", "Battery", true),
    ALERTS(2, "Alertas", "Alerts", true),
    SENSORS(2, "Sensores", "Sensors", false),
    SYSTEM(3, "Sistema", "System", false),
    GPU(3, "Gráficos", "Graphics", false),
    DISPLAY(3, "Pantalla", "Display", false);

    final int page;
    final String es, en;
    final boolean pinned;

    Tile(int page, String es, String en, boolean pinned) {
        this.page = page;
        this.es = es;
        this.en = en;
        this.pinned = pinned;
    }

    String title(Panel panel) { return panel.t(es, en); }
}
