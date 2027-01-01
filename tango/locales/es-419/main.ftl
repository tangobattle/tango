# Everything Tango says, in this language.

# Endonym for this locale; shown in the language picker.
LANGUAGE = Español (Latinoamérica)
window-title = Tango
    .running = Tango (en ejecución)
# Tooltip on the top bar's close button (fullscreen only).
window-quit = Salir de Tango
crash =
    ¡Oops, Tango ha encontrado un error y se ha estrellado!

    Cuando informe de este fallo, incluya el siguiente archivo de registro:

    { $path }
crash-no-log =
    ¡Oops, Tango ha encontrado un error y se ha estrellado!

    { $error }
discord-presence-looking = Buscando pelea
discord-presence-in-single-player = En partida de un jugador
discord-presence-in-lobby = En sala
discord-presence-in-progress = Partida en progreso
# === translations ===
tab-play = Jugar
tab-replays = Repeticiones
tab-patches = Parches
tab-settings = Ajustes
play-no-game = Ningún juego seleccionado
save-actions = Acciones de guardado
save-open-folder = Abrir carpeta
save-duplicate = Duplicar
save-rename = Renombrar
save-delete = Eliminar
save-rename-confirm = Renombrar
save-delete-confirm = Eliminar
save-action-cancel = Cancelar
save-delete-prompt = ¿Eliminar { $name }?
save-name-placeholder = Nombre nuevo
save-new = Guardado nuevo
save-new-confirm = Crear
save-template-default = (predeterminado)
empty-scanning-title = Analizando tu biblioteca…
empty-scanning-body = Leyendo ROMs, partidas guardadas y parches.
empty-no-roms-title = No se encontraron ROMs
empty-no-roms-body = Coloca tus archivos .gba de Battle Network / Rockman EXE en:
empty-no-saves-title = Sin guardados para este juego
empty-no-saves-body = Coloca un .sav para este juego en:
empty-no-saves-body-web = Agrega un .sav para este juego.
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = falló
play-no-patch = Sin parche
play-version-placeholder = —
play-link-code = Código de conexión (déjalo vacío para generar uno aleatorio)
play-training = Entrenamiento
training-opponent-view = Vista del oponente
opponent-view-off = Desactivado
opponent-view-picture-in-picture = Imagen en imagen
opponent-view-stack-horizontally = Apilar horizontalmente
opponent-view-stack-vertically = Apilar verticalmente
training-swap = Cambiar de lado
play-fight = ¡Netbattle!
play-cancel = Cancelar
play-status-connecting = Conectando al servidor de emparejamiento…
play-status-direct-connecting = Conectando al rival…
play-status-waiting-opponent = Esperando al rival…
play-status-negotiating = Negociando…
play-status-failed = Conexión fallida
play-status-signaling-version-too-old = Esta versión de Tango es demasiado antigua para jugar en línea. Actualiza Tango.
play-status-signaling-version-too-new = El servidor de emparejamiento está desactualizado para esta versión de Tango.
play-status-signaling-rejected = El servidor de emparejamiento rechazó la conexión: { $reason }
play-status-signaling-unreachable = No se pudo contactar al servidor de emparejamiento: { $error }
play-status-signaling-failed = Emparejamiento fallido: { $error }
play-status-peer-connection-failed = No se pudo conectar con el otro jugador: { $error }
play-status-negotiate-expected-hello = El otro jugador no envió el saludo esperado.
play-status-negotiate-version-too-old = El otro jugador está usando una versión más antigua de Tango.
play-status-negotiate-version-too-new = El otro jugador está usando una versión más nueva de Tango.
play-status-negotiate-failed = Ocurrió un error durante la negociación: { $error }
lobby-waiting = Esperando…
lobby-no-game = (sin juego seleccionado)
lobby-latency = Ping: { $ms } ms
lobby-latency-direct = Ping (directo): { $ms } ms
lobby-latency-relayed = Ping (retransmitido): { $ms } ms
lobby-direct-host = Alojando en el puerto UDP: { $port }
lobby-direct-connect = Conectando vía UDP: { $target }
lobby-handshake = Intercambiando ajustes…
lobby-match-type = Tipo de partida
lobby-frame-delay-suggest = Sugerir según el ping
lobby-no-match-types = (no hay tipos de partida para este juego)
lobby-pick-game-first = Primero elige un juego
lobby-compat-ok = Compatible — listos para jugar.
lobby-compat-missing-game = Un lado no eligió juego.
lobby-compat-missing-rom = El juego o el parche no está instalado en ambos lados.
lobby-compat-fetching-patch = Descargando el parche para esta partida…
lobby-compat-fetching-patch-progress = Descargando el parche para esta partida… { $percent }%
lobby-compat-patch-failed = No se pudo descargar el parche para esta partida
lobby-compat-version-mismatch = Las versiones del juego no coinciden (parche / ROM distintos).
lobby-compat-sim-too-old = El netplay de este juego cambió desde la versión de Tango de tu rival — necesita actualizar.
lobby-compat-sim-too-new = El netplay de este juego cambió desde tu versión de Tango — necesitas actualizar.
lobby-compat-match-mismatch = El tipo de partida no coincide.
lobby-game-mismatch = Los juegos no coinciden
lobby-game-mismatch-theirs = Tu rival está usando { $game }.
lobby-ready = Listo
lobby-unready = No listo
lobby-match-starting = Iniciando…
lobby-blind-mine = Ocultar configuración
lobby-blind-peer-on = El rival está ocultando su configuración.
lobby-blind-self-on = Estás ocultando tu configuración.
session-opponent = Configuración del rival
session-self = Mi configuración
session-dock-self = Acoplar mi configuración
session-dock-opponent = Acoplar configuración del rival
session-build-warning-title = El rival tiene una configuración no válida
session-build-warning-show-violations = Ver infracciones
session-build-warning-hide-violations = Ocultar infracciones
session-stat-skew = Desfase
# Reconnect / data folder / save-view tabs
session-stat-lead = Ventaja
session-results-victory = ¡Victoria!
session-results-defeat = Derrota
session-results-draw = Empate
session-results-no-contest = Partida finalizada
session-results-disconnected = El oponente se desconectó
session-results-no-rounds = La partida terminó antes de que se decidiera una ronda.
session-results-vs = vs { $nickname }
session-results-you = Tú
session-results-round = Ronda { $number }
session-results-draws = { $count ->
    [one] 1 ronda terminó en empate
   *[other] { $count } rondas terminaron en empate
}
session-results-watch-replay = Ver repetición
session-results-done = Listo
save-copy = Copiar
copied = ¡Copiado!
# Patch card editor
save-empty = Este guardado no tiene datos para esta vista.
replays-filter-all-games = Todos los juegos
replays-filter-any-time = Cualquier fecha
replays-filter-past-day = Últimas 24 horas
replays-filter-past-week = Última semana
replays-filter-past-month = Último mes
replays-filter-past-year = Último año
replays-filter-search-placeholder = Buscar repeticiones…
replays-analyzing = Analizando repetición…
replays-show-incomplete = Mostrar incompletas
replays-direct-marker = (directo)
replays-watch = Ver
replays-export = Exportar
replays-export-progress = Renderizando…
replays-export-cancel = Cancelar
replays-export-cancelling = Cancelando…
replays-export-success = Renderización completada.
replays-export-error = Renderizado fallido: { $error }
replays-export-no-ffmpeg = se necesita ffmpeg. Instálalo y vuelve a intentarlo.
replays-export-no-rounds = no hay rondas seleccionadas para exportar
replays-export-open = Abrir video
replays-export-scale = Escala
replays-export-scale-raw = sin procesar
replays-export-twosided = Dos lados
replays-export-rounds = Rondas:
replays-export-setup = Preparación
replays-export-rounds-analyzing = Rondas: analizando la partida…
replays-export-save-as = Guardar como…
playback-close = Cerrar
playback-play = Reproducir
playback-pause = Pausar
playback-next-frame = Siguiente cuadro
playback-speed = Velocidad
playback-speed-custom-screen = 2× durante cualquier pantalla Custom
playback-input-display = Mostrar entradas (I)
playback-clip-start = Marcar inicio del clip
playback-clip-end = Marcar fin del clip
playback-clip-clear = Borrar marcas del clip
playback-clip-export = Exportar clip
playback-disconnect = Desconectar
playback-disconnect-prompt = ¿Desconectarse de esta partida?
playback-disconnect-detail = Terminarás la partida con tu rival.
playback-cancel = Cancelar
playback-reconnecting = Conexión perdida
playback-reconnecting-detail = Reconectando…
playback-priming-match = Iniciando la partida…
playback-priming-match-detail = Ambos juegos están arrancando hasta su combate.
playback-priming-peer = Esperando a tu rival…
playback-priming-peer-detail = Su juego todavía está arrancando.
playback-priming-replay = Iniciando la repetición…
playback-priming-replay-detail = Los juegos están arrancando hasta su combate.
playback-priming-elapsed = { $secs } s
replays-select-prompt = Selecciona una repetición.
replays-streamer-hidden = Historial de HP y chips oculto en modo streamer.
replays-streamer-show = Mostrar
replays-queue-add = Agregar a la cola
replays-queue-count = { $n } en cola
replays-queue-play = Reproducir cola
replays-queue-clear = Vaciar cola
replays-queue-missing = Falta el archivo de repetición
replays-queue-up-next = { $n } a continuación
playback-queue-autoplay = Reproducir automáticamente la siguiente de la cola
replays-scanning = Analizando repeticiones…
play-opponent = Rival
replays-round-count = { $count ->
    [one] 1 ronda
   *[other] { $count } rondas
}
replays-incomplete = incompleto
play-you = Tú
patches-refresh = Actualizar
patches-refreshing = Actualizando…
patches-refresh-failed = Falló la actualización: { $error }
patches-install = Instalar
patches-uninstall = Quitar
patches-installed = Instalado
patches-cancel = Cancelar descarga
replays-patch-downloading = Descargando el parche de esta repetición…
replays-patch-downloading-progress = Descargando el parche de esta repetición… { $percent }%
replays-patch-download-failed = No se pudo descargar el parche de esta repetición
replays-watch-in-lobby = Sal de la sala para ver una repetición.
patches-downloading = Descargando…
patches-downloading-progress = Descargando… { $percent }%
patches-download-failed = Falló la descarga
patches-retry = Reintentar
patches-reveal-package = Mostrar paquete
patches-open-folder = Abrir carpeta
patches-favorite = Favorito
patches-unfavorite = Quitar favorito
patches-search-placeholder = Buscar parches…
patches-filter-all = Todos
patches-filter-installed = Instalados
patches-filter-available = Disponibles
patches-select-prompt = Selecciona un parche.
patches-scanning = Analizando parches…
patches-readme-placeholder = Este parche no tiene README.
patches-details-authors = Autores:
patches-details-license = Licencia:
    .all-rights-reserved = Todos los derechos reservados
patches-details-source = Sitio web:
patches-details-games = Juegos compatibles:
patches-netplay-compatibility = Compatibilidad de netplay:
patches-netplay-isolated = Solo esta versión
patches-netplay-vanilla = Compatible con el juego sin parche
patches-netplay-group = Compatible con: { $group }
settings-section-general = General
settings-section-graphics = Gráficos
settings-section-netplay = Netplay
settings-section-audio = Audio
settings-volume = Volumen
settings-nickname = Apodo
settings-language = Lenguaje
settings-streamer-mode = Modo streamer
settings-section-about = Acerca de
settings-about-made-with = Hecho con
settings-about-show = Créditos y licencias
about-credits = Créditos
about-credits-note = Quiénes hicieron Tango
about-font = Fuente
about-no-license = Sin licencia indicada
about-no-license-file = El paquete no incluye un archivo de licencia. Su licencia es la indicada arriba.
settings-section-input = Controles
settings-input-press-key = Presiona una tecla
settings-input-press-button = Presiona un botón
settings-input-add-key = Agregar una tecla
settings-input-add-button = Agregar un botón
settings-input-remove = Quitar { $input }
settings-input-reset = Restablecer controles
settings-input-keyboard = Teclado
settings-input-controller = Control
input-key-move = Mover
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = Start
input-key-select = Select
input-key-mic = Soplar al micrófono
input-key-speed-up = Avance rápido
input-key-setups = Mostrar configuraciones
input-gamepad-south = Botón inferior
input-gamepad-east = Botón derecho
input-gamepad-west = Botón izquierdo
input-gamepad-north = Botón superior
input-gamepad-dpad = Cruceta { $arrow }
input-gamepad-left-stick = Stick izq. { $arrow }
input-gamepad-right-stick = Stick der. { $arrow }
input-gamepad-touchpad = Panel táctil
settings-theme = Tema
settings-theme-dark = Oscuro
settings-theme-light = Claro
settings-accent = Color de acento
settings-accent-tango-green = Verde Tango
settings-accent-megaman-blue = Azul MegaMan
settings-accent-protoman-red = Rojo ProtoMan
settings-accent-roll-pink = Rosa Roll
settings-accent-gutsman-yellow = Amarillo GutsMan
settings-accent-bass-purple = Morado Bass
settings-group-patches = Parches
settings-matchmaking-endpoint = Salida de emparejamiento
settings-data-folder = Carpeta de datos
settings-data-folder-change = Cambiar…
settings-files = Archivos
files-add = Agregar archivos…
files-download = Descargar
files-added = Agregados. ROMs: { $roms } · Partidas guardadas: { $saves } · Repeticiones: { $replays }
files-unknown = No es una ROM, una partida guardada ni una repetición: { $count }
welcome-step-roms-description-web = Elige tus ROMs de Battle Network / Rockman EXE (.gba, .nds). Este navegador las guarda.
welcome-step-roms-description-mobile = Elige tus ROMs de Battle Network / Rockman EXE (.gba, .nds). Tango guarda una copia de cada una.
settings-patch-repo = Repositorio de parches
settings-enable-patch-autoupdate = Auto actualización
settings-allow-prerelease-upgrades = Incluir versiones preliminares al buscar actualizaciones
settings-netplay-frame-delay = Retardo de fotogramas
settings-use-relay = Usar servidor relay
settings-use-relay-auto = Automático
settings-use-relay-always = Siempre
settings-use-relay-never = Nunca
settings-window-size = Tamaño de ventana
settings-fullscreen = Pantalla completa
settings-video-filter = Filtro de vídeo
    .null = Ninguno
    .hq2x = hq2x
    .hq3x = hq3x
    .hq4x = hq4x
    .mmpx = MMPX
settings-ui-scale = Escala de interfaz
settings-fractional-scaling = Escalado fraccional
settings-ds-screen-stacking = Disposición
settings-ds-screen-stacking-horizontal = Horizontal
settings-ds-screen-stacking-vertical = Vertical
settings-ds-screen-stacking-primary-only = Solo pantalla principal
settings-ds-primary-screen = Pantalla principal
settings-ds-primary-screen-upper = Pantalla superior
settings-ds-primary-screen-touch = Pantalla táctil
settings-hide-emulator-border = Ocultar borde del emulador
updater-latest-version = Última versión: { $version }
updater-checking = Buscando actualizaciones…
updater-available = Tango v{ $version } está disponible.
updater-update-now = Actualizar ahora
updater-not-now = Ahora no
updater-up-to-date = v{ $version } (al día)
updater-updating = Actualizando a Tango v{ $version }…
updater-failed = No se pudo actualizar a Tango v{ $version }.
welcome-title = ¡Bienvenido a Tango!
welcome-subtitle = Solo faltan unos pasos para que puedas empezar a jugar.
welcome-continue = ¡Estoy listo/a!
welcome-step-roms = Agrega tus ROMs
welcome-step-roms-description = Coloca tus archivos .gba de Battle Network / Rockman EXE en:
welcome-step-roms-detected = { $count } ROMs detectados.
welcome-step-nickname = Pon tu apodo
welcome-step-nickname-description = Puedes cambiarlo en cualquier momento en Ajustes.
# Auto Battle Data editor
welcome-open-folder = Abrir carpeta
welcome-roms-needed = Agrega al menos un ROM para continuar.
rescan = Reanalizar
save-review = Revisar
save-tab-navicust = NaviCust
save-tab-folder = Folder
save-tab-patch-cards = Patch Cards
save-tab-auto-battle-data = Auto Battle Data
save-file = Archivo { $num }
folder-group = Agrupar por chip
folder-group-short = Agrupar
save-copy-image = Copiar como imagen
save-edit = Editar
save-edit-save = Guardar
save-edit-cancel = Cancelar
folder-edit-folder = Folder
folder-class-standard = Estándar
folder-count-chips = Chips
folder-count-navi = Navi
folder-count-mega = Mega
folder-count-giga = Giga
folder-count-dark = Dark
folder-count-regular = Reg
folder-count-tag = Tag
folder-count-run = MB
folder-count-slot-in = Slot-in
build-chip-unknown = Chip n.º { $id }
build-patch-card-unknown = Tarjeta de parche n.º { $id }
build-navicust-part-unknown = Pieza de NaviCust n.º { $id }
build-violation-navicust-materialization = La cuadrícula materializada de NaviCust no coincide con las piezas instaladas.
build-violation-chip-illegal-for-program-deck = No es un chip de programa válido para esta ranura.
build-violation-program-deck-exceeds-memory = El deck conectado usa { $used }MB; su capacidad es de { $limit }MB.
build-violation-slot-in-chip-exceeds-memory = Este chip SLOT IN usa { $used }MB; el límite es de { $limit }MB.
build-violation-program-deck-missing-navi = El deck de programa no tiene un chip Navi válido.
build-violation = { $subject }: { $reason }
build-violation-patch-cards-exceed-memory = Memoria total de Patch Cards: { $used }MB; el límite es { $limit }MB.
build-violation-patch-card4-wrong-slot-reason = Instalada en la ranura Mod Card { $actual_slot }; pertenece a { $expected_slot }.
build-violation-patch-card4-not-in-catalog-reason = La ranura Mod Card { $actual_slot } no está en el catálogo de este juego.
build-violation-folder-not-full = { $required ->
    [one] El Folder contiene { $used } del único chip requerido.
   *[other] El Folder contiene { $used } de los { $required } chips requeridos.
}
build-violation-chip-illegal-for-game = No está en esta edición del juego.
build-violation-chip-other-version = De { $other }; no es válido en { $version }.
build-violation-chip-code-unavailable = Este código no está disponible para este chip.
build-violation-too-many-copies-of-chip = { $used ->
    [one] Hay 1 copia instalada; el límite es { $limit }.
   *[other] Hay { $used } copias instaladas; el límite es { $limit }.
}
build-violation-too-many-navi-chips = { $used ->
    [one] El Folder contiene 1 chip Navi; el límite es { $limit }.
   *[other] El Folder contiene { $used } chips Navi; el límite es { $limit }.
}
build-violation-too-many-mega-chips = { $used ->
    [one] El Folder contiene 1 chip Mega; el límite es { $limit }.
   *[other] El Folder contiene { $used } chips Mega; el límite es { $limit }.
}
build-violation-too-many-giga-chips = { $used ->
    [one] El Folder contiene 1 chip Giga; el límite es { $limit }.
   *[other] El Folder contiene { $used } chips Giga; el límite es { $limit }.
}
build-violation-too-many-dark-chips = { $used ->
    [one] El Folder contiene 1 chip Dark; el límite es { $limit }.
   *[other] El Folder contiene { $used } chips Dark; el límite es { $limit }.
}
build-violation-regular-chip-exceeds-memory = El chip Reg usa { $used }MB; el límite es { $limit }MB.
build-violation-tag-chips-exceed-memory = Los chips Tag usan { $used }MB; el límite es { $limit }MB.
build-violation-navicust-invalid-shape-reason = Colocada en la cuadrícula con una forma no válida.
save-edit-sort = Ordenar
save-edit-clear = Borrar todo
folder-sort-id = ID
folder-sort-name = Nombre
folder-sort-code = Código
folder-sort-attack = Ataque
folder-sort-ap = AP
folder-sort-element = Elemento
folder-sort-mb = MB
folder-sort-hp = HP
folder-sort-sp = SP
navi-base-hp = HP
navi-buster-attack = Ataque
navi-buster-rapid = Rapidez
navi-buster-charge = Carga
navicust-edit-grid = NaviCust
navicust-edit-rotate = Rotar
navicust-edit-compress = Comprimir
navicust-edit-uncompress = Descomprimir
navicust-board = Tablero
navicust-command-line = Línea de comando
navicust-plus-part = Pieza plus
navicust-out-of-bounds = Fuera del tablero
navicust-color = Color
navicust-size = Tamaño
navicust-in-hand = En la mano
navicust-put-away = Guardar
navicust-click-to-put-away = Clic para guardar
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = Nombre
patch-card-sort-mb = MB
patch-card4-none = Ninguna
mod-card-max-hp = HP máx. +{ $amount }
mod-card-buster-attack = Ataque del Buster { $level }
mod-card-b-button = Botón B: { $shot }
mod-card-b-charge = B cargado: { $shot }
mod-card-b-left = B + ←: { $shot }
mod-card-custom = Custom +{ $amount }
mod-card-mega-folder = Mega chips +{ $amount }
mod-card-giga-folder = Giga chips +{ $amount }
mod-card-triple-supporter = Triple Supporter
mod-card-full-synchro = Full Synchro
mod-card-all-guard = All Guard
mod-card-panel-step = { $panel ->
    [broken] Pisada: panel roto
    [cracked] Pisada: panel agrietado
    [metal] Pisada: panel de metal
   *[holy] Pisada: panel sagrado
}
mod-card-aura = { $aura ->
    [barrier-100] Barrier 100
    [barrier-200] Barrier 200
   *[life-aura] LifeAura
}
mod-card-soul = { $soul ->
    [roll] Roll Soul
    [guts] Guts Soul
    [wind] Wind Soul
    [search] Search Soul
    [fire] Fire Soul
    [thunder] Thunder Soul
    [proto] Proto Soul
    [number] Number Soul
    [metal] Metal Soul
    [junk] Junk Soul
    [aqua] Aqua Soul
   *[wood] Wood Soul
}
mod-card-color = { $color ->
    [red] MegaMan rojo
    [yellow] MegaMan amarillo
    [white] MegaMan blanco
   *[green] MegaMan verde
}
mod-card-pet-menu = { $color ->
    [blue] Menú del PET: azul
    [pink] Menú del PET: rosa
    [green] Menú del PET: verde
   *[black] Menú del PET: negro
}
mod-card-shot = { $shot ->
    [zap-ring] Zap Ring
    [water-gun] Pistola de agua
    [flower] Flor
    [reflect] Reflejo
    [guts-machine-gun] Guts Machine Gun
    [trap] Chip trampa al azar
    [cracked-panel] Panel agrietado
    [poison-panel] Panel venenoso
    [grass-panel] Panel de hierba
   *[ice-panel] Panel de hielo
}
mod-card-bug = { $bug ->
    [confused] Empieza el combate confundido
    [auto-move] Avanza solo
    [hp] Bug de HP
    [custom-hp] Bug de HP en Custom
    [custom-less] Custom −1
   *[poison-step] Pisada: panel venenoso
}
auto-battle-data-secondary-standard-chips = Standard chips (secundarios)
auto-battle-data-standard-chips = Standard chips
auto-battle-data-mega-chips = Mega chips
auto-battle-data-giga-chip = Giga chip
auto-battle-data-combos = Combos
auto-battle-data-program-advance = Program advance
auto-battle-data-edit-used = Usos
auto-battle-data-edit-secondary = Sec.
save-tab-program-deck = Program Deck
save-tab-party = Equipo
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = Slot-in { $max }MB
party-partners = Compañeros
party-in-party = Ya en el equipo
party-free = Libres
party-needs-slots = { $count ->
    [one] Necesita { $count } ranura
   *[other] Necesita { $count } ranuras
}
bn5ds-leader = Líder
bn5ds-team-none = (ninguno)
bn5ds-chip-attack = Chip
bn5ds-partycust-empty = Sin programas
build-violation-partycust-gauge = { $used ->
    [one] El medidor del personalizador usa 1 bloque; el límite es { $limit }.
   *[other] El medidor del personalizador usa { $used } bloques; el límite es { $limit }.
}
build-violation-partycust-gauge-with-program = { $cost ->
    [one] Este programa usa 1 bloque; el total es { $used }; el límite es { $limit }.
   *[other] Este programa usa { $cost } bloques; el total es { $used }; el límite es { $limit }.
}
build-violation-partycust-copies = { $used ->
    [one] 1 copia equipada; el límite es { $limit }.
   *[other] { $used } copias equipadas; el límite es { $limit }.
}
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = Elegir un juego
play-saves-count = { $count ->
    [one] 1 guardado
   *[other] { $count } guardados
}
play-no-rom = No se encontró la ROM
play-patch = Parche
play-version = Versión
play-solo = Jugar solo
save-error-empty = Escribe un nombre.
save-error-invalid = No se puede usar ese nombre.
save-error-exists = Ya hay un guardado con ese nombre.
save-error-failed = No funcionó: { $error }
hint-move = Mover
hint-choose = Elegir
hint-back = Volver
hint-close = Cerrar
hint-cancel = Cancelar
hint-game = Elegir un juego
hint-tab = Cambiar de pestaña
hint-copy = Copiar
session-resume = Continuar
session-quit = Salir del juego
session-failed = No se pudo iniciar el juego
session-failed-close = Aceptar
hint-menu = Menú
replay-seek = Saltar
replay-controls = Controles
replay-key-space = Espacio
replay-stop = Dejar de ver
replay-missing-rom = Falta en tu biblioteca un juego que necesita.
hint-setting = Cambiar un ajuste
lobby-is-ready = Listo
lobby-not-ready = No listo
lobby-code-label = Código de enlace
lobby-send-code = Envíaselo a tu oponente.
lobby-copy = Copiar
lobby-copied = Copiado
lobby-match = Partida
lobby-link = Conexión
lobby-not-connected = Sin conexión
lobby-on = Sí
lobby-off = No
hint-drop = Soltar
hint-place = Colocar
hint-replace = Reemplazar
hint-regular = Regular
hint-tag = Tag
hint-reorder = Mover
hint-remove = Quitar
hint-pick-up = Levantar
hint-put-in = Poner
hint-take = Tomar
hint-add = Agregar
edit-navi = Navi
edit-search = Buscar…
edit-card-installed = Instalada
edit-card-needs = Necesita { $mb }MB
edit-library = Biblioteca
edit-cards = Tarjetas
edit-not-legal = Esta configuración rompe las reglas del juego.
edit-other-versions = Mostrar chips de otras versiones
edit-cant-save = No se puede guardar: { $problem }
edit-save-anyway-title = Esta configuración rompe las reglas del juego. ¿Guardarla de todos modos?
edit-save-anyway-body = En una partida, se le avisa a tu rival que tu configuración no es válida y puede ver por qué.
edit-save-anyway = Guardar de todos modos
edit-no-regular = Este juego no tiene chip Regular.
edit-no-tag = Este juego no tiene chips Tag.
edit-tag-not-regular = Un chip Tag no puede ser el chip Regular.
edit-regular-not-tag = El chip Regular no puede ser un chip Tag.
edit-navicust-full = El NaviCust está lleno.
edit-folder-full = La carpeta está llena.
edit-add-chips = Agregar chips
edit-no-chips-found = No se encontraron chips.
edit-no-cards-found = No se encontraron tarjetas.
edit-no-programs-found = No se encontraron programas.
edit-all = Todos
edit-part-doesnt-fit = No cabe ahí.
edit-not-saved = No se guardó la partida: { $error }
edit-discard-title = ¿Descartar los cambios?
edit-discard = Descartar
edit-keep-editing = Seguir editando
hint-switch = Activar/desactivar
hint-count = Contar
hint-type-count = Escribir cantidad
hint-zero = Cero
edit-slot = Ranura
edit-effects = Efectos
edit-bugs = Bugs
edit-slots = Ranuras
edit-empty = Vacío
edit-up = Subir
edit-down = Bajar
edit-cost = Costo
edit-programs = Programas
edit-solid-parts = Piezas sólidas
edit-plus-parts = Piezas plus
edit-file = Archivo
edit-armor = Armadura
edit-style = Estilo
edit-style-off-color = Demasiadas piezas de otro color
edit-ex-code = Código EX
edit-ex-code-none = Ninguno
edit-part-copies = Sus otras copias no cabrían comprimidas igual.
navicust-bug = { $bug ->
    [movement] Bug de movimiento
    [hp] Bug de HP
    [custom-hp] Bug de HP en Custom
    [panel] Bug de paneles
    [buster] Bug del Buster
    [shot] Bug del disparo con B
    [gauge] Barra Custom lenta
    [encounters] Más encuentros
    [support] Sin Navi de apoyo
    [result] Solo Zennys
    [auto-chips] Los chips se usan solos
    [poison-step] Deja paneles venenosos al pisar
    [half-hp] HP a la mitad
   *[custom] Custom −{ $amount }
}
replays-chart-none = No hay gráfica de PS para esta repetición.
link-connection = Conexión
link-jitter = Fluctuación
link-seat = Puesto
link-round-trip = Ida y vuelta
link-rollback = Retroceso
link-speed = Velocidad
