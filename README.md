# Personal Panel

## Android

Descarga `personal-panel-android.apk` desde [Releases](https://github.com/moder-io/personal-panel/releases/latest) y ábrela en Android 8 o posterior. El panel nativo usa el idioma del sistema (español o inglés), no solicita permisos y actualiza cada dos segundos mientras está visible.

- RAM y CPU con 30 muestras. La RAM refleja todo el dispositivo. La CPU indica el porcentaje de la capacidad de los núcleos disponibles que consume Personal Panel.
- Swap si se puede leer, almacenamiento de datos interno, tráfico total de subida y bajada por segundo, batería y sensores ambientales disponibles.
- Renderizador, OpenGL ES, hardware, Android, arquitectura, kernel, parche y tiempo encendido. El uso global de CPU, la carga de GPU y la VRAM quedan fuera del alcance de esta edición.
- Alertas con RAM al 90 % o más y batería en descarga al 15 % o menos. La primera lectura de velocidad requiere dos muestras.

La edición móvil cubre la monitorización local. La administración Linux, la terminal, las notas y las tareas pertenecen a la edición de escritorio.

### Compilar la APK

Usa JDK 17 o posterior, Node, zip y Android SDK con `platforms;android-35` y `build-tools;35.0.0`. Define `ANDROID_HOME` y ejecuta `android/build.sh`. El resultado es `target/personal-panel-unsigned.apk`. Para firmar, indica un almacén externo de una sola clave en `PANEL_KEYSTORE` y proporciona `PANEL_PASSWORD` mediante el entorno. El script verifica la firma de `target/personal-panel-android.apk`. Conserva la misma clave para futuras actualizaciones.

Al publicar, espera al borrador generado por el workflow del tag. Verifica los tres paquetes Linux y sus sumas, añade la APK firmada del mismo commit, sustituye SHA256SUMS con las cuatro sumas y verifica las descargas antes de hacer pública la versión.

## Linux

Aplicación de escritorio Linux para consultar el equipo, gestionar tareas del sistema y organizar notas, tareas y accesos rápidos. Usa Rust y Tauri 2 con una interfaz React y TypeScript embebida. Se abre desde el menú de aplicaciones y funciona sin conexión. El programa no inicia un servidor HTTP ni requiere un navegador externo para su interfaz.

[![CI](https://github.com/moder-io/personal-panel/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/moder-io/personal-panel/actions/workflows/ci.yml)

Consulta el [estado de las funcionalidades](FEATURES.md) para ver operaciones disponibles, requisitos y trabajo pendiente.

## Instalación

Descarga los paquetes de escritorio para Linux x86-64 desde la [última release de GitHub](https://github.com/moder-io/personal-panel/releases/latest). La versión `0.1.0` corresponde al prototipo anterior, que usaba HTTP local.

Descarga también `SHA256SUMS`. Comprueba todos los paquetes que hayas descargado y revisa que cada uno indique `OK`:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

En Fedora, instala el RPM desde el directorio de descargas:

```sh
sudo dnf install ./personal-panel-linux-x86_64.rpm
```

En Debian o Ubuntu, instala el DEB:

```sh
sudo apt install ./personal-panel-linux-x86_64.deb
```

Los dos paquetes registran **Personal Panel** en el menú de aplicaciones. Para usar el AppImage:

```sh
chmod +x ./personal-panel-linux-x86_64.AppImage
./personal-panel-linux-x86_64.AppImage
```

Ejecuta la aplicación con tu usuario de escritorio.

En sesiones Wayland con el controlador propietario de NVIDIA, Personal Panel desactiva la composición acelerada y el renderizado DMA-BUF de WebKitGTK para evitar cierres en el controlador gráfico. La aplicación respeta los valores de `WEBKIT_DISABLE_COMPOSITING_MODE` y `WEBKIT_DISABLE_DMABUF_RENDERER` que ya estén definidos.

## Compilar

Requiere Rust estable, Node 22 y las [dependencias de Tauri 2 para Linux](https://v2.tauri.app/start/prerequisites/#linux). En Fedora:

```sh
sudo dnf install gcc gcc-c++ make pkgconf-pkg-config webkit2gtk4.1-devel \
  openssl-devel librsvg2-devel libappindicator-gtk3-devel libxdo-devel \
  wget curl file rpm-build
npm ci
npm run tauri build -- -- --locked
```

Los paquetes se generan en `target/release/bundle/`. Para trabajar sobre el ejecutable sin empaquetarlo, usa `npm run tauri build -- --no-bundle`. Para ejecutar comprobaciones:

```sh
npm run build
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Perfil y configuración

Los ajustes permiten elegir idioma, tema, color, frecuencia de muestreo y tarjetas visibles, así como ordenar las tarjetas. El perfil guarda notas, tareas y preferencias bajo el directorio de datos de usuario de Tauri. La exportación JSON incluye las notas y tareas. El inicio automático es una preferencia del escritorio y debe habilitarse en cada equipo.

Puedes seguir utilizando un archivo base `${XDG_CONFIG_HOME:-$HOME/.config}/personal-panel/config.json`. Usa el [ejemplo completo](examples/config.json) como referencia. Las preferencias guardadas desde la aplicación prevalecen sobre el archivo base. Las notas y tareas de la antigua web estaban en el almacenamiento del navegador de esa versión y requieren copia manual.

El panel intenta restaurar el tamaño y estado de la ventana. La restauración de la posición depende del compositor, especialmente en Wayland. La bandeja y las notificaciones dependen del escritorio. Los botones de preferencias de KDE abren módulos de Plasma mediante comandos con destinos fijos.

## Arquitectura

```mermaid
flowchart LR
    W["WebView local · React y TypeScript"] -->|"IPC de Tauri"| R["Panel nativo · Rust"]
    R --> L["Kernel, sysfs y herramientas del sistema"]
    R --> T["Terminales locales · PTY"]
    R --> P["Perfil y configuración locales"]
```

- `src/config.rs` valida la configuración base y los perfiles.
- `src/metrics.rs` y `src/linux.rs` leen datos del kernel, sysfs y herramientas del sistema.
- `src/controls.rs` define operaciones explícitas y validadas para dispositivos, redes, aplicaciones, audio y servicios.
- `src/files.rs` implementa análisis de archivos y copias comprimidas.
- `src/terminal.rs` gestiona las sesiones PTY de Bash, Zsh y Fish.
- [`web/`](web/) contiene la interfaz React, sus estilos y las traducciones.
- `tauri.conf.json` define la ventana, la política de contenido y los paquetes instalables.

Licencia [MIT](LICENSE).
