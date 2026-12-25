# Personal Panel

Monitoriza tu dispositivo con el panel nativo de [Android](#android) o utiliza la aplicación de [Linux](#linux) para consultar el sistema, administrarlo y organizar notas y tareas. Ambas ediciones funcionan localmente. Consulta el [inventario de funciones](FEATURES.md) para conocer las diferencias.

## Android

[Descargar la APK firmada](https://github.com/moder-io/personal-panel/releases/latest/download/personal-panel-android.apk) · [Versiones y sumas SHA-256](https://github.com/moder-io/personal-panel/releases)

Abre la APK en Android 8 o posterior. Si tienes una versión anterior, instálala encima para actualizar. La aplicación no solicita permisos adicionales. Desde 1.2.0 el icono adaptativo cubre el fondo del lanzador y admite el modo temático en lanzadores compatibles con Android 13 o posterior.

### Personalizar el panel

<img src="docs/android/resumen.png" alt="Resumen con aviso de batería baja y gráficos de recursos" width="230"> <img src="docs/android/oscuro.png" alt="Mis tarjetas con el tema oscuro y Material You" width="230"> <img src="docs/android/ajustes.png" alt="Ajustes de apariencia e idioma" width="230">

1. Abre **Ajustes** en la barra inferior o lateral. En **Apariencia**, selecciona el tema del sistema, claro u oscuro. Toca una muestra para elegir menta, violeta, azul o coral. Desde Android 12, la quinta muestra activa **Material You** y sigue los colores del sistema. También puedes cambiar el idioma y activar la vista compacta o los gráficos.
2. En **Mediciones**, elige una actualización cada 1, 2, 5, 10 o 30 segundos. Cambia las unidades de red y los umbrales de RAM alta, espacio ocupado y batería baja. Los valores iniciales son 2 segundos, KiB/s, 90 % de RAM, 90 % de almacenamiento y 15 % de batería.
3. En **Pantalla de inicio**, elige Resumen, Recursos, Energía o Equipo. La selección se aplicará en el siguiente inicio de la app.
4. En **Resumen**, toca **Editar** junto a **Mis tarjetas**. En **Tarjetas del resumen**, marca las métricas que quieras consultar y usa las flechas para cambiar su orden. Las tarjetas ocultas siguen disponibles en su sección. Si desmarcas todas, el resumen mostrará un acceso a los ajustes.
5. En Recursos, Energía o Equipo, toca la estrella para añadir o quitar una tarjeta del resumen.
6. Toca un indicador o una tarjeta para localizar la métrica resaltada en su sección. Con **Atrás** vuelves a la posición anterior del resumen. Usa **Pausar** para examinar una lectura y **Reanudar** para volver a medir.

Las alertas activas aparecen en la parte superior del resumen, incluso si ocultas la tarjeta de alertas. Toca el aviso para revisar el detalle.

Los cambios se guardan automáticamente en el móvil. **Restablecer ajustes** pide confirmación y recupera las preferencias iniciales. La edición móvil dispone de [métricas locales y gráficos](FEATURES.md#android-15). Las funciones de administración, terminal, notas y tareas son exclusivas de Linux.

### Compilar la APK

Usa JDK 17 o posterior, Node, zip y Android SDK con `platforms;android-35` y `build-tools;35.0.0`. Define `ANDROID_HOME` y ejecuta `android/build.sh`. El resultado es `target/personal-panel-unsigned.apk`. Para firmar, indica un almacén externo de una sola clave en `PANEL_KEYSTORE` y proporciona `PANEL_PASSWORD` mediante el entorno. El script verifica la firma de `target/personal-panel-android.apk`. Conserva la misma clave para futuras actualizaciones.

El código Java se encuentra en `android/src`. El manifiesto declara la actividad de inicio y los recursos adaptativos están en `android/res`. La compilación obtiene la versión de `package.json`. CI comprueba la APK sin acceder a la firma.

Para probar una actualización, instala la APK firmada en un emulador aislado con `adb install -r target/personal-panel-android.apk`. Comprueba el icono en el cajón de aplicaciones, las cinco secciones, los dos idiomas, la pausa y la persistencia tras cerrar y volver a abrir. Prueba también el restablecimiento con datos ficticios.

Al publicar, espera al borrador generado por el workflow del tag. Verifica los tres paquetes Linux y sus sumas, añade la APK firmada del mismo commit, sustituye SHA256SUMS con las cuatro sumas y verifica las descargas antes de hacer pública la versión.

## Linux

Aplicación de escritorio Linux para consultar el equipo, gestionar tareas del sistema y organizar notas, tareas y accesos rápidos. Usa Rust y Tauri 2 con una interfaz React y TypeScript embebida. Se abre desde el menú de aplicaciones y funciona sin conexión. El programa no inicia un servidor HTTP ni requiere un navegador externo para su interfaz.

[![CI](https://github.com/moder-io/personal-panel/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/moder-io/personal-panel/actions/workflows/ci.yml)

Consulta el [estado de las funcionalidades](FEATURES.md) para ver operaciones disponibles, requisitos y trabajo pendiente.

### Instalación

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

### Compilar

Tras instalar las dependencias de Linux y ejecutar `npm ci`, usa `make check` con GNU Make para compilar la interfaz, validar el formato de Rust, ejecutar Clippy y pasar las pruebas de escritorio.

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

### Perfil y configuración

Los ajustes permiten elegir idioma, tema, color, frecuencia de muestreo y tarjetas visibles, así como ordenar las tarjetas. El perfil guarda notas, tareas y preferencias bajo el directorio de datos de usuario de Tauri. La exportación JSON incluye las notas y tareas. El inicio automático es una preferencia del escritorio y debe habilitarse en cada equipo.

Puedes seguir utilizando un archivo base `${XDG_CONFIG_HOME:-$HOME/.config}/personal-panel/config.json`. Usa el [ejemplo completo](examples/config.json) como referencia. Las preferencias guardadas desde la aplicación prevalecen sobre el archivo base. Las notas y tareas de la antigua web estaban en el almacenamiento del navegador de esa versión y requieren copia manual.

El panel intenta restaurar el tamaño y estado de la ventana. La restauración de la posición depende del compositor, especialmente en Wayland. La bandeja y las notificaciones dependen del escritorio. Los botones de preferencias de KDE abren módulos de Plasma mediante comandos con destinos fijos.

### Arquitectura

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
