# Personal Panel

Panel personal para Fedora y otras distribuciones Linux. Ejecuta un binario Rust y abre el panel en tu navegador. La interfaz está integrada en el ejecutable y funciona sin conexión.

- **Sistema** · CPU, memoria, espacio de disco, batería, distribución, kernel y tiempo de actividad.
- **Organización** · Enlaces agrupados, notas y tareas con estado de completado.
- **Personalización** · Español e inglés, tema claro u oscuro o según el sistema, color de acento, orden y visibilidad de los módulos, discos e intervalo de actualización.

## Instalación

Descarga el archivo para Linux en [Releases](https://github.com/moder-io/personal-panel/releases). Ejecuta `uname -m` para saber si tu equipo usa `x86_64` o `aarch64`. Los binarios de la release se compilan en Ubuntu 24.04 y requieren glibc compatible.

Desde el directorio de descargas:

```sh
tar -xzf "personal-panel-linux-$(uname -m).tar.gz"
install -Dm755 personal-panel ~/.local/bin/personal-panel
~/.local/bin/personal-panel
```

Abre [127.0.0.1:8765](http://127.0.0.1:8765). Usa `--port 9000` si necesitas otro puerto.

### Compilar en Fedora

```sh
sudo dnf install rust cargo gcc git
git clone https://github.com/moder-io/personal-panel.git
cd personal-panel
cargo build --release --locked
install -Dm755 target/release/personal-panel ~/.local/bin/personal-panel
~/.local/bin/personal-panel
```

## Configuración

Crea `${XDG_CONFIG_HOME:-$HOME/.config}/personal-panel/config.json` o pasa `--config /ruta/config.json`. Puedes copiar el [ejemplo completo](examples/config.json) o indicar solo los campos que quieres cambiar. Reinicia el panel para que se apliquen los cambios.

```json
{
  "title": "Equipo de trabajo",
  "language": "es",
  "theme": "system",
  "accent": "#9cc9fa",
  "refreshSeconds": 10,
  "widgets": ["system", "cpu", "disk", "links", "notes"],
  "disks": ["/", "/home"],
  "links": [
    {"name": "Fedora", "url": "https://fedoraproject.org", "group": "Linux"}
  ]
}
```

| Campo | Valores |
| --- | --- |
| `title` | Nombre que aparece en el panel y en la pestaña. |
| `language` | `es` o `en`. |
| `theme` | `dark`, `light` o `system`. El selector del panel guarda una preferencia por navegador. |
| `accent` | Color hexadecimal `#RRGGBB`. |
| `refreshSeconds` | Intervalo entre lecturas, de 1 a 300 segundos. |
| `widgets` | Lista ordenada de módulos sin duplicados. Admite `cpu`, `memory`, `disk`, `system`, `battery`, `links`, `notes` y `tasks`. |
| `disks` | Rutas absolutas. Cada ruta muestra el uso del sistema de archivos que la contiene. |
| `links` | Objetos con `name`, `url` HTTP(S) y `group` opcional. |

```sh
~/.local/bin/personal-panel --config /ruta/config.json --check-config
```

Las notas, tareas y preferencias se guardan en el almacenamiento local del navegador. Se conservan al reiniciar el panel. Cada combinación de navegador, dirección y puerto tiene sus propios datos. Borrar los datos del sitio elimina ese contenido. El servidor escucha en IPv4 local y las métricas se leen directamente del equipo.

## Inicio automático con systemd

Desde el repositorio clonado, después de instalar el binario:

```sh
install -Dm644 deploy/personal-panel.service "${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user/personal-panel.service"
systemctl --user daemon-reload
systemctl --user enable --now personal-panel.service
```

Puedes consultar los registros con `journalctl --user -u personal-panel.service`.

## Desarrollo

- `src/` contiene el servidor, la validación de configuración y las métricas de Linux.
- `web/` contiene la interfaz HTML, CSS y JavaScript embebida en el binario.
- `examples/` contiene la configuración de ejemplo, que también sirve de configuración integrada.
- `deploy/` contiene la unidad de systemd para el usuario.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked
```

Licencia [MIT](LICENSE).
