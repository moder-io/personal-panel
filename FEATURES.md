# Estado de las funcionalidades
La [edición Android](README.md#android) tiene su propio alcance de monitorización. Este inventario describe Linux.


Las operaciones sensibles piden confirmación. Cuando systemd, UDisks2 u otro servicio requiere autorización, se usa su política del sistema. El resultado depende del servicio, del hardware y de la sesión. Las consultas fallidas o las dependencias ausentes se indican en la interfaz.

| Área | Disponible | Pendiente o condicionado |
| --- | --- | --- |
| Escritorio | Ventana Tauri con marco del sistema, icono, lanzador de paquete, bandeja, instancia única, autoinicio, notificaciones y restauración de tamaño | La posición depende del compositor. La bandeja necesita soporte del escritorio |
| Dashboard | CPU y RAM con historial de la sesión, swap, discos, batería, GPU si el controlador expone uso, sensores, medidor de tráfico, escritorio y kernel, alertas de memoria y batería, acciones vía logind, tarjetas editables, notas y tareas con edición, búsqueda y filtros | Métricas GPU ampliadas por proveedor, alertas de otros subsistemas y consumo de batería |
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
| Mantenimiento | Medición no destructiva, archivos grandes y duplicados con hash bajo límites de recursos | Cachés, papelera, huérfanos, registros antiguos, vista previa de limpieza y registro de mantenimiento |
| Seguridad | Consultas de firewall, sesiones, Secure Boot, SELinux y AppArmor si la herramienta está disponible, gestión de usuarios abre KDE | Configurar firewall y permisos, grupos, cifrado, autenticación e inventario de actualizaciones de seguridad |
| Periféricos | Inventario CUPS, SANE, USB, Bluetooth y medios cuando hay herramientas, accesos a ajustes de impresora, Bluetooth, teclado y ratón en KDE | Gestión interna completa, cámaras y mandos |
| Diagnóstico | Errores recientes de systemd/kernel, servicios fallidos y exportación JSON por diálogo nativo | Diagnóstico guiado por subsistema y propuestas de reparación |
| Terminal | PTY real, pestañas, Bash/Zsh/Fish si están instalados, historial del shell, fuente, colores y portapapeles | Preferencias de terminal persistentes |
| Copias | Copia manual de un archivo o carpeta a TAR.GZ confirmado, sin sobrescribir destinos | Programación, Timeshift, restauración asistida y catálogo de copias |
| Ajustes | Español/inglés, temas, acento, frecuencia, tarjetas visibles y orden, perfil local, exportación/importación, modo de solo lectura ante errores del perfil, autoinicio, bandeja y notificaciones | Visibilidad de módulos de navegación e historial de actividad |

El escáner usa tamaño lógico, omite enlaces simbólicos y otros dispositivos, cuenta una sola vez archivos con enlaces duros y compara por SHA-256 los candidatos de 64 KiB o más. Se limita a 100 000 entradas y a 512 MiB de lectura para hashes. Las copias manuales no cruzan a otros sistemas de archivos.

Las alertas nativas de batería y memoria se emiten al detectar la condición en el dashboard activo si las notificaciones están habilitadas. La aplicación no monitoriza esas condiciones cuando está cerrada.
