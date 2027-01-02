# Estado de las funcionalidades

## Android 1.5

La [guía de instalación y uso](README.md#android) explica cómo actualizar desde versiones anteriores. El panel usa servicios locales de Android y no necesita permisos adicionales.

| Sección | Funciones y alcance |
| --- | --- |
| Resumen | Selección y orden de las once tarjetas. Toca una para resaltar la métrica en su sección. Atrás recupera la posición del resumen. |
| Recursos | RAM del teléfono, CPU consumida por la app, partición interna de datos, swap si se puede consultar y tráfico total del dispositivo. CPU y RAM conservan hasta 30 muestras por sesión. |
| Energía | Nivel y estado de carga, alertas en pantalla, temperatura de batería, luz, presión, humedad y temperatura ambiente cuando el dispositivo las facilita. |
| Equipo | Android, arquitectura, kernel, tiempo encendido, parche de seguridad, renderizador, OpenGL ES, dimensiones disponibles para la app y densidad lógica. |
| Ajustes | Aspecto, idioma, unidades, frecuencia, límites de alerta, sección inicial y tarjetas del resumen. Las preferencias se guardan en el dispositivo. |

### Funciones del panel móvil

- **Lectura rápida.** Los indicadores de RAM usada, almacenamiento ocupado y batería restante abren su sección al tocarlos. Se pueden ocultar en Ajustes independientemente de las tarjetas y sus gráficos.
- **Seguimiento.** La hora corresponde a la última lectura. El resumen muestra gráficos compactos de RAM y CPU. Toca una tarjeta para consultar en Recursos la media, el pico y el número de muestras de las últimas 30 lecturas. Reanudar la medición inicia una serie nueva.
- **Pausa.** La lectura congelada se conserva al navegar y al girar el móvil. Cambiar una preferencia en Ajustes reinicia las mediciones.
- **Favoritos.** Las estrellas de Recursos, Energía y Equipo permiten añadir o quitar tarjetas sin abrir Ajustes. El orden se controla desde Ajustes.
- **Personalización.** Cuatro colores manuales y Material You desde Android 12, temas claro, oscuro y automático, vista compacta, gráficos opcionales e idiomas español e inglés.
- **Navegación y accesibilidad.** Barra lateral desde 600 dp y barra inferior en ventanas estrechas. Si falta espacio para el texto, se mantienen los iconos con sus descripciones. Cinco destinos con estado de selección y etiquetas para lectores de pantalla en indicadores, estrellas y muestras de color.
- **Privacidad y consumo.** Las preferencias son locales. El historial vive en memoria. El muestreo se detiene al salir de la app o entrar en Ajustes.

### Cómo interpretar los datos

- El porcentaje de CPU expresa el tiempo consumido por Personal Panel respecto a la capacidad de los núcleos disponibles. Android puede restringir las lecturas globales. La edición móvil no ofrece consumo global de CPU, ocupación de GPU ni VRAM.
- La primera velocidad de red y el primer porcentaje de CPU necesitan dos lecturas. El tráfico suma las interfaces del dispositivo. La unidad predeterminada es KiB/s. Puedes cambiarla a Mb/s.
- Las barras de RAM y CPU representan porcentajes de 0 a 100 por muestra. Las barras de batería y almacenamiento reflejan el nivel actual. Los gráficos se pueden ocultar.
- Por defecto, la tarjeta Alertas avisa si la RAM o el almacenamiento ocupado alcanzan el 90 % o si la batería baja al 15 % durante la descarga. Los límites son configurables. Las alertas se muestran dentro de la aplicación, con un acceso destacado en el resumen.
- Pausar conserva la última lectura visible. Reanudar comienza una sesión nueva. Entrar en Ajustes o salir de la aplicación también detiene el muestreo. Las preferencias persisten y los históricos son temporales.

## Linux

Las operaciones sensibles piden confirmación. Cuando systemd, UDisks2 u otro servicio requiere autorización, se usa su política del sistema. El resultado depende del servicio, del hardware y de la sesión. Las consultas fallidas o las dependencias ausentes se indican en la interfaz.

| Área | Disponible | Pendiente o condicionado |
| --- | --- | --- |
| Escritorio | Ventana Tauri con marco del sistema, icono, lanzador de paquete, bandeja, instancia única, autoinicio, notificaciones y restauración de tamaño | La posición depende del compositor. La bandeja necesita soporte del escritorio |
| Dashboard | CPU y RAM con historial de la sesión, swap, discos, batería, GPU si el controlador expone uso, sensores, medidor de tráfico, escritorio y kernel, alertas de memoria y batería, acciones vía logind, tarjetas editables, notas y tareas con edición, búsqueda, destacadas al principio y fecha límite opcional. Los filtros de hoy, atrasadas y sin fecha muestran solo pendientes y se combinan con la búsqueda y las destacadas | Métricas GPU ampliadas por proveedor, alertas de otros subsistemas y consumo de batería |
| Hardware | Inventario DMI, CPU por núcleo, frecuencia, utilización, gobernadores visibles, GPU/PCI/USB, controlador de dispositivos PCI, temperaturas, ventiladores y voltajes vía hwmon | Módulos físicos de RAM, control y calibración de ventiladores |
| Procesos | Listado, búsqueda, filtros, orden, árbol, PID/UID, RAM, CPU, I/O, afinidad y prioridad visibles, SIGTERM/SIGSTOP/SIGCONT para procesos propios | Cambio de prioridad y afinidad, tráfico por proceso |
| Almacenamiento | Inventario con lsblk, uso por volumen, tasas de I/O, montar y desmontar mediante UDisks2, abrir puntos de montaje y análisis de carpetas, archivos grandes y duplicados, SMART y temperatura ATA mediante UDisks2 si hay datos | SMART NVMe y expulsión de dispositivos |
| Red | Interfaces, IP, sockets, perfiles existentes de NetworkManager, conexión/desconexión por UUID, radio Wi-Fi, datos de Bluetooth | Edición de IP y DNS, alta de redes, diagnósticos de latencia/DNS. Con KDE, Bluetooth y edición de conexiones se abren en Plasma |
| Pantallas | Detección KScreen en KDE y xrandr cuando está disponible, acceso a configuración nativa de KDE y luz nocturna | Controles internos y soporte de otros escritorios. HDR, brillo y refresco dependen del hardware y compositor |
| Audio | Inventario PipeWire/PulseAudio, volumen y mute de fuente/salida predeterminadas, selección por ID de PipeWire | Balance, perfiles y controles individuales internos. KDE abre su mezclador para configuración adicional |
| Aplicaciones | Inventario XDG, Flatpak y Snap cuando están presentes, lanzamiento de aplicaciones, acceso a predeterminadas en KDE | Instalación, actualización, desinstalación, historial, APT/DNF/Pacman/Zypper y AppImage |
| Servicios y arranque | Servicios de usuario/sistema, iniciar, detener, reiniciar, habilitar y deshabilitar, consultas de temporizadores, arranque y fallos | Edición interna de programas de inicio, gestión de temporizadores. En KDE se abre el módulo de inicio automático |
| Personalización | Tema y colores del panel. Plasma ofrece accesos a fondo, temas, iconos, fuentes, cursores, atajos, ventanas y efectos | Edición interna, paneles de Plasma y adaptadores GNOME u otros |
| Energía | Consulta y selección de perfiles con power-profiles-daemon, UPower para batería, ajustes de PowerDevil en KDE | Cambiar gobernadores, límites de carga, ventiladores y políticas desde la aplicación |
| Mantenimiento | Medición no destructiva, archivos grandes y duplicados con hash bajo límites de recursos. El informe suma el tamaño lógico de las copias adicionales, cuenta una vez cada inodo y muestra hasta 50 grupos por tamaño repetido | Cachés, papelera, huérfanos, registros antiguos, vista previa de limpieza y registro de mantenimiento |
| Seguridad | Consultas de firewall, sesiones, Secure Boot, SELinux y AppArmor si la herramienta está disponible, gestión de usuarios abre KDE | Configurar firewall y permisos, grupos, cifrado, autenticación e inventario de actualizaciones de seguridad |
| Periféricos | Inventario CUPS, SANE, USB, Bluetooth y medios cuando hay herramientas, accesos a ajustes de impresora, Bluetooth, teclado y ratón en KDE | Gestión interna completa, cámaras y mandos |
| Diagnóstico | Errores recientes de systemd/kernel, servicios fallidos y exportación JSON por diálogo nativo | Diagnóstico guiado por subsistema y propuestas de reparación |
| Terminal | PTY real, pestañas, Bash/Zsh/Fish si están instalados, historial del shell, fuente, colores y portapapeles | Preferencias de terminal persistentes |
| Copias | Copia manual de un archivo o carpeta a TAR.GZ confirmado, sin sobrescribir destinos | Programación, Timeshift, restauración asistida y catálogo de copias |
| Ajustes | Español/inglés, temas, acento, frecuencia, tarjetas visibles y orden, perfil local, exportación/importación, modo de solo lectura ante errores del perfil, autoinicio, bandeja y notificaciones | Visibilidad de módulos de navegación e historial de actividad |

El escáner usa tamaño lógico, omite enlaces simbólicos y otros dispositivos, cuenta una sola vez archivos con enlaces duros y compara por SHA-256 los candidatos de 64 KiB o más. Se limita a 100 000 entradas y a 512 MiB de lectura para hashes. Las copias manuales no cruzan a otros sistemas de archivos.

Las alertas nativas de batería y memoria se emiten al detectar la condición en el dashboard activo si las notificaciones están habilitadas. La aplicación no monitoriza esas condiciones cuando está cerrada.

### Centro de control de Linux

En **Equipo → Centro de control** puedes consultar unidades fallidas del sistema y la sesión, uso de disco, instalaciones RPM recientes y accesos a los módulos de administración. La vista se renueva al abrirla o al pulsar **Actualizar vista**.

La integración opcional con systemd consulta `entorno.timer` y los últimos 300 mensajes de `entorno.service`. Muestra hasta 30 archivos `entorno-*.tar.gz` de `~/.local/state/entorno/copias`. La fecha de Restic procede del registro y puede corresponder a una ejecución anterior. Verifica el repositorio para comprobar su integridad.

Los accesos dependen del software instalado. Usa solo scripts de confianza en `~/.local/bin`. El diálogo nativo muestra la ruta y los argumentos antes de abrir Dev Center (`agente panel`) o ejecutar en Kitty los comandos locales `copias verificar`, `copia-externa estado|verificar|restaurar`, `diagnostico`, `actualizar` y la consulta de Podman. Los scripts externos determinan el resultado y deben implementar esas operaciones, incluida la restauración en una carpeta nueva. Los paquetes no incluyen estos scripts ni las copias del usuario.
