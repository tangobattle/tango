# Everything Tango says, in this language.

# Endonym for this locale; shown in the language picker.
LANGUAGE = Deutsch
window-title = Tango
    .running = Tango (läuft)
# Tooltip on the top bar's close button (fullscreen only).
window-quit = Tango beenden
crash =
    Oops, Tango ist auf einen Fehler gestoßen und ist abgestürzt!

    Wenn Sie diesen Absturz melden, fügen Sie bitte die folgende Protokolldatei bei:

    { $path }
crash-no-log =
    Oops, Tango ist auf einen Fehler gestoßen und abgestürzt!

    { $error }
discord-presence-looking = Suche nach einem Kampf
discord-presence-in-single-player = Im Einzelspieler
discord-presence-in-lobby = In der Lobby
discord-presence-in-progress = Spiel im Gange
# === translations ===
tab-play = Spielen
tab-replays = Wiederholungen
tab-patches = Patches
tab-settings = Einstellungen
play-no-game = Kein Spiel ausgewählt
save-actions = Spielstand-Aktionen
save-open-folder = Ordner öffnen
save-duplicate = Duplizieren
save-rename = Umbenennen
save-delete = Löschen
save-rename-confirm = Umbenennen
save-delete-confirm = Löschen
save-action-cancel = Abbrechen
save-delete-prompt = { $name } löschen?
save-name-placeholder = Neuer Name
save-new = Neuer Speicherstand
save-new-confirm = Erstellen
save-template-default = (Standard)
empty-scanning-title = Bibliothek wird durchsucht…
empty-scanning-body = ROMs, Speicherstände und Patches werden gelesen.
empty-no-roms-title = Keine Spiel-ROMs gefunden
empty-no-roms-body = Lege deine Battle Network / Rockman EXE .gba-Dateien hier ab:
empty-no-saves-title = Keine Speicherstände für dieses Spiel
empty-no-saves-body = Lege eine .sav-Datei für dieses Spiel hier ab:
empty-no-saves-body-web = Füge einen .sav-Spielstand für dieses Spiel hinzu.
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = fehlgeschlagen
play-no-patch = Kein Patch
play-version-placeholder = —
play-link-code = Link-Code (leer lassen für einen zufälligen)
play-training = Training
training-opponent-view = Gegneransicht
opponent-view-off = Aus
opponent-view-picture-in-picture = Bild-in-Bild
opponent-view-stack-horizontally = Horizontal anordnen
opponent-view-stack-vertically = Vertikal anordnen
training-swap = Seiten wechseln
play-fight = Kämpfen!
play-cancel = Abbrechen
play-status-connecting = Verbinde mit Matchmaking-Server…
play-status-direct-connecting = Verbinde mit Gegner…
play-status-waiting-opponent = Warte auf Gegner…
play-status-negotiating = Verhandle…
play-status-failed = Verbindung fehlgeschlagen
play-status-signaling-version-too-old = Diese Version von Tango ist zu alt für das Online-Spiel. Bitte aktualisiere Tango.
play-status-signaling-version-too-new = Der Matchmaking-Server ist für diese Version von Tango veraltet.
play-status-signaling-rejected = Der Matchmaking-Server hat die Verbindung abgelehnt: { $reason }
play-status-signaling-unreachable = Matchmaking-Server nicht erreichbar: { $error }
play-status-signaling-failed = Matchmaking fehlgeschlagen: { $error }
play-status-peer-connection-failed = Verbindung zum anderen Spieler fehlgeschlagen: { $error }
play-status-negotiate-expected-hello = Der andere Spieler hat den erwarteten Handshake nicht gesendet.
play-status-negotiate-version-too-old = Der andere Spieler verwendet eine ältere Version von Tango.
play-status-negotiate-version-too-new = Der andere Spieler verwendet eine neuere Version von Tango.
play-status-negotiate-failed = Bei der Verhandlung ist ein Fehler aufgetreten: { $error }
lobby-waiting = Warten…
lobby-no-game = (kein Spiel gewählt)
lobby-latency = Ping: { $ms } ms
lobby-latency-direct = Ping (direkt): { $ms } ms
lobby-latency-relayed = Ping (weitergeleitet): { $ms } ms
lobby-direct-host = Hosten auf UDP-Port: { $port }
lobby-direct-connect = Verbinden über UDP: { $target }
lobby-handshake = Tausche Einstellungen aus…
lobby-match-type = Match-Typ
lobby-frame-delay-suggest = Anhand des Pings vorschlagen
lobby-no-match-types = (keine Match-Typen für dieses Spiel)
lobby-pick-game-first = Wähle zuerst ein Spiel
lobby-compat-ok = Kompatibel — spielbereit.
lobby-compat-missing-game = Eine Seite hat kein Spiel gewählt.
lobby-compat-missing-rom = Spiel oder Patch ist nicht auf beiden Seiten installiert.
lobby-compat-fetching-patch = Patch für dieses Match wird heruntergeladen…
lobby-compat-fetching-patch-progress = Patch für dieses Match wird heruntergeladen… { $percent }%
lobby-compat-patch-failed = Patch für dieses Match konnte nicht heruntergeladen werden
lobby-compat-version-mismatch = Spielversionen stimmen nicht überein (anderer Patch / ROM).
lobby-compat-sim-too-old = Das Netplay dieses Spiels hat sich seit der Tango-Version deines Gegners geändert — er muss aktualisieren.
lobby-compat-sim-too-new = Das Netplay dieses Spiels hat sich seit deiner Tango-Version geändert — du musst aktualisieren.
lobby-compat-match-mismatch = Match-Typ stimmt nicht überein.
lobby-game-mismatch = Die Spiele passen nicht zusammen
lobby-game-mismatch-theirs = Dein Gegner spielt { $game }.
lobby-ready = Bereit
lobby-unready = Nicht bereit
lobby-match-starting = Beginnt…
lobby-blind-mine = Setup verbergen
lobby-blind-peer-on = Gegner verbirgt sein Setup.
lobby-blind-self-on = Du verbirgst dein Setup.
session-opponent = Gegner-Setup
session-self = Mein Setup
session-dock-self = Mein Setup andocken
session-dock-opponent = Gegner-Setup andocken
session-build-warning-title = Der Gegner hat ein ungültiges Setup
session-build-warning-show-violations = Verstöße anzeigen
session-build-warning-hide-violations = Verstöße ausblenden
session-stat-skew = Versatz
# Reconnect / data folder / save-view tabs
session-stat-lead = Vorsprung
session-results-victory = Sieg!
session-results-defeat = Niederlage
session-results-draw = Unentschieden
session-results-no-contest = Match beendet
session-results-disconnected = Gegner hat die Verbindung getrennt
session-results-no-rounds = Das Match endete, bevor eine Runde entschieden wurde.
session-results-vs = gegen { $nickname }
session-results-you = Du
session-results-round = Runde { $number }
session-results-draws = { $count ->
    [one] 1 Runde endete unentschieden
   *[other] { $count } Runden endeten unentschieden
}
session-results-watch-replay = Replay ansehen
session-results-done = Fertig
save-copy = Kopieren
copied = Kopiert!
# Patch card editor
save-empty = Dieser Speicherstand hat keine Daten für diese Ansicht.
replays-filter-all-games = Alle Spiele
replays-filter-any-time = Beliebige Zeit
replays-filter-past-day = Letzte 24 Stunden
replays-filter-past-week = Letzte Woche
replays-filter-past-month = Letzter Monat
replays-filter-past-year = Letztes Jahr
replays-filter-search-placeholder = Replays durchsuchen…
replays-analyzing = Replay wird analysiert…
replays-show-incomplete = Unvollständige anzeigen
replays-direct-marker = (direkt)
replays-watch = Ansehen
replays-export = Export
replays-export-progress = Wird gerendert…
replays-export-cancel = Abbrechen
replays-export-cancelling = Wird abgebrochen…
replays-export-success = Rendern abgeschlossen.
replays-export-error = Rendern fehlgeschlagen: { $error }
replays-export-no-ffmpeg = ffmpeg wird benötigt. Installiere es und versuche es erneut.
replays-export-no-rounds = keine Runden für den Export ausgewählt
replays-export-open = Öffnen
replays-export-scale = Skalierung
replays-export-scale-raw = roh
replays-export-twosided = Beidseitig
replays-export-rounds = Runden:
replays-export-setup = Vorbereitung
replays-export-rounds-analyzing = Runden: Match wird analysiert…
replays-export-save-as = Speichern unter…
playback-close = Schließen
playback-play = Abspielen
playback-pause = Pause
playback-next-frame = Nächstes Bild
playback-speed = Geschwindigkeit
playback-speed-custom-screen = 2× während eines Custom-Bildschirms
playback-input-display = Eingabeanzeige (I)
playback-clip-start = Clip-Anfang setzen
playback-clip-end = Clip-Ende setzen
playback-clip-clear = Clip-Markierungen löschen
playback-clip-export = Clip exportieren
playback-disconnect = Trennen
playback-disconnect-prompt = Verbindung zu dieser Partie trennen?
playback-disconnect-detail = Du beendest damit die Partie mit deinem Gegner.
playback-cancel = Abbrechen
playback-reconnecting = Verbindung verloren
playback-reconnecting-detail = Verbindung wird wiederhergestellt…
playback-priming-match = Partie wird gestartet…
playback-priming-match-detail = Beide Spiele werden bis zu ihrem Kampf hochgefahren.
playback-priming-peer = Warten auf deinen Gegner…
playback-priming-peer-detail = Sein Spiel startet noch.
playback-priming-replay = Wiederholung wird gestartet…
playback-priming-replay-detail = Die Spiele werden bis zu ihrem Kampf hochgefahren.
playback-priming-elapsed = { $secs } s
replays-select-prompt = Wähle eine Wiederholung.
replays-streamer-hidden = HP- und Chip-Verlauf im Streamer-Modus ausgeblendet.
replays-streamer-show = Anzeigen
replays-queue-add = Zur Warteschlange hinzufügen
replays-queue-count = { $n } in Warteschlange
replays-queue-play = Warteschlange abspielen
replays-queue-clear = Warteschlange leeren
replays-queue-missing = Wiederholungsdatei fehlt
replays-queue-up-next = { $n } als Nächstes
playback-queue-autoplay = Nächste in der Warteschlange automatisch abspielen
replays-scanning = Wiederholungen werden durchsucht…
play-opponent = Gegner
replays-round-count = { $count ->
    [one] 1 Runde
   *[other] { $count } Runden
}
replays-incomplete = unvollständig
play-you = Du
patches-refresh = Aktualisieren
patches-refreshing = Wird aktualisiert…
patches-refresh-failed = Aktualisieren fehlgeschlagen: { $error }
patches-install = Installieren
patches-uninstall = Entfernen
patches-installed = Installiert
patches-cancel = Download abbrechen
replays-patch-downloading = Patch dieser Wiederholung wird heruntergeladen…
replays-patch-downloading-progress = Patch dieser Wiederholung wird heruntergeladen… { $percent }%
replays-patch-download-failed = Patch dieser Wiederholung konnte nicht heruntergeladen werden
replays-watch-in-lobby = Verlasse die Lobby, um eine Wiederholung anzusehen.
patches-downloading = Wird heruntergeladen…
patches-downloading-progress = Wird heruntergeladen… { $percent }%
patches-download-failed = Download fehlgeschlagen
patches-retry = Erneut versuchen
patches-reveal-package = Paket anzeigen
patches-open-folder = Ordner öffnen
patches-favorite = Favorit
patches-unfavorite = Favorit entfernen
patches-search-placeholder = Patches suchen …
patches-filter-all = Alle
patches-filter-installed = Installiert
patches-filter-available = Verfügbar
patches-select-prompt = Wähle einen Patch.
patches-scanning = Patches werden durchsucht…
patches-readme-placeholder = Dieser Patch hat keine README.
patches-details-authors = Autoren:
patches-details-license = Lizenz:
    .all-rights-reserved = Alle Rechte vorbehalten
patches-details-source = Webseite:
patches-details-games = Unterstützte Spiele:
patches-netplay-compatibility = Netplay-Kompatibilität:
patches-netplay-isolated = Nur diese Version
patches-netplay-vanilla = Spielbar mit dem ungepatchten Spiel
patches-netplay-group = Spielbar mit: { $group }
settings-section-general = Allgemein
settings-section-graphics = Grafik
settings-section-netplay = Netplay
settings-section-audio = Audio
settings-volume = Lautstärke
settings-nickname = Nickname
settings-language = Sprache
settings-streamer-mode = Streamer-Modus
settings-section-about = Info
settings-about-made-with = Erstellt mit
settings-about-show = Mitwirkende und Lizenzen
about-credits = Mitwirkende
about-credits-note = Wer Tango gemacht hat
about-font = Schriftart
about-no-license = Keine Lizenz angegeben
about-no-license-file = Das Paket enthält keine Lizenzdatei. Es gilt die oben genannte Lizenz.
settings-section-input = Steuerung
settings-input-press-key = Drücke eine Taste
settings-input-press-button = Drücke einen Knopf
settings-input-add-key = Taste hinzufügen
settings-input-add-button = Knopf hinzufügen
settings-input-remove = { $input } entfernen
settings-input-reset = Steuerung zurücksetzen
settings-input-keyboard = Tastatur
settings-input-controller = Controller
input-key-move = Bewegen
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = Start
input-key-select = Select
input-key-mic = Ins Mikrofon pusten
input-key-speed-up = Schnellvorlauf
input-key-setups = Setups anzeigen
input-gamepad-south = Untere Taste
input-gamepad-east = Rechte Taste
input-gamepad-west = Linke Taste
input-gamepad-north = Obere Taste
input-gamepad-dpad = Steuerkreuz { $arrow }
input-gamepad-left-stick = L-Stick { $arrow }
input-gamepad-right-stick = R-Stick { $arrow }
input-gamepad-touchpad = Touchpad
settings-theme = Theme
settings-theme-dark = Dunkel
settings-theme-light = Hell
settings-accent = Akzentfarbe
settings-accent-tango-green = Tango-Grün
settings-accent-megaman-blue = MegaMan-Blau
settings-accent-protoman-red = ProtoMan-Rot
settings-accent-roll-pink = Roll-Rosa
settings-accent-gutsman-yellow = GutsMan-Gelb
settings-accent-bass-purple = Bass-Lila
settings-group-patches = Patches
settings-matchmaking-endpoint = Matchmaking-Endpunkt
settings-data-folder = Datenordner
settings-data-folder-change = Ändern…
settings-files = Dateien
files-add = Dateien hinzufügen…
files-download = Herunterladen
files-added = Hinzugefügt. ROMs: { $roms } · Spielstände: { $saves } · Wiederholungen: { $replays }
files-unknown = Weder ROM noch Spielstand noch Wiederholung: { $count }
welcome-step-roms-description-web = Wähle deine Battle Network / Rockman EXE ROMs (.gba, .nds) aus. Dieser Browser bewahrt sie auf.
welcome-step-roms-description-mobile = Wähle deine Battle Network / Rockman EXE ROMs (.gba, .nds) aus. Tango bewahrt von jedem eine Kopie auf.
settings-patch-repo = Patch-Repository
settings-enable-patch-autoupdate = Aktiviere automatische Aktualisierung
settings-allow-prerelease-upgrades = Vorabversionen bei Update-Suche einbeziehen
settings-netplay-frame-delay = Frame-Verzögerung
settings-use-relay = Relay-Server verwenden
settings-use-relay-auto = Automatisch
settings-use-relay-always = Immer
settings-use-relay-never = Nie
settings-window-size = Fenstergröße
settings-fullscreen = Vollbild
settings-video-filter = Video-Filter
    .null = Keine
    .hq2x = hq2x
    .hq3x = hq3x
    .hq4x = hq4x
    .mmpx = MMPX
settings-ui-scale = UI-Skalierung
settings-fractional-scaling = Fraktionale Skalierung
settings-ds-screen-stacking = Anordnung
settings-ds-screen-stacking-horizontal = Horizontal
settings-ds-screen-stacking-vertical = Vertikal
settings-ds-screen-stacking-primary-only = Nur primärer Bildschirm
settings-ds-primary-screen = Primärer Bildschirm
settings-ds-primary-screen-upper = Oberer Bildschirm
settings-ds-primary-screen-touch = Touchscreen
settings-hide-emulator-border = Emulator-Rahmen ausblenden
updater-latest-version = Neueste Version: { $version }
updater-checking = Suche nach Updates…
updater-available = Tango v{ $version } ist verfügbar.
updater-update-now = Jetzt aktualisieren
updater-not-now = Nicht jetzt
updater-up-to-date = v{ $version } (aktuell)
updater-updating = Update auf Tango v{ $version }…
updater-failed = Update auf Tango v{ $version } fehlgeschlagen.
welcome-title = Willkommen bei Tango!
welcome-subtitle = Es gibt nur ein paar Schritte zu erledigen, bevor du spielen kannst.
welcome-continue = Ich bin fertig!
welcome-step-roms = ROMs hinzufügen
welcome-step-roms-description = Lege deine Battle Network / Rockman EXE .gba-Dateien hier ab:
welcome-step-roms-detected = { $count } ROMs erkannt.
welcome-step-nickname = Lege deinen Spitznamen fest
welcome-step-nickname-description = Du kannst ihn jederzeit in den Einstellungen ändern.
# Auto Battle Data editor
welcome-open-folder = Ordner öffnen
welcome-roms-needed = Füge mindestens ein ROM hinzu, um fortzufahren.
rescan = Erneut suchen
save-review = Ansehen
save-tab-navicust = NaviCust
save-tab-folder = Ordner
save-tab-patch-cards = Patch Cards
save-tab-auto-battle-data = Auto Battle Data
save-file = Datei { $num }
folder-group = Nach Chip gruppieren
folder-group-short = Gruppieren
save-copy-image = Als Bild kopieren
save-edit = Bearbeiten
save-edit-save = Speichern
save-edit-cancel = Abbrechen
folder-edit-folder = Ordner
folder-class-standard = Standard
folder-count-chips = Chips
folder-count-navi = Navi
folder-count-mega = Mega
folder-count-giga = Giga
folder-count-dark = Dark
folder-count-regular = Reg
folder-count-tag = Tag
folder-count-run = MB
folder-count-slot-in = Slot-in
build-chip-unknown = Chip Nr. { $id }
build-patch-card-unknown = Patch-Karte Nr. { $id }
build-navicust-part-unknown = NaviCust-Teil Nr. { $id }
build-violation-navicust-materialization = Das materialisierte NaviCust-Raster stimmt nicht mit den installierten Teilen überein.
build-violation-chip-illegal-for-program-deck = Kein zulässiger Programm-Chip für diesen Deckplatz.
build-violation-program-deck-exceeds-memory = Das verkabelte Deck nutzt { $used }MB; seine Kapazität beträgt { $limit }MB.
build-violation-slot-in-chip-exceeds-memory = Dieser SLOT-IN-Chip nutzt { $used }MB; das Limit beträgt { $limit }MB.
build-violation-program-deck-missing-navi = Im Programmdeck fehlt ein zulässiger Navi-Chip.
build-violation = { $subject }: { $reason }
build-violation-patch-cards-exceed-memory = Gesamter Patch-Card-Speicher: { $used }MB; das Limit beträgt { $limit }MB.
build-violation-patch-card4-wrong-slot-reason = An Mod-Card-Platz { $actual_slot } installiert; gehört aber auf { $expected_slot }.
build-violation-patch-card4-not-in-catalog-reason = Mod-Card-Platz { $actual_slot } ist nicht im Katalog dieses Spiels enthalten.
build-violation-folder-not-full = { $required ->
    [one] Der Ordner enthält { $used } von 1 erforderlichen Chip.
   *[other] Der Ordner enthält { $used } der erforderlichen { $required } Chips.
}
build-violation-chip-illegal-for-game = In dieser Ausgabe des Spiels nicht enthalten.
build-violation-chip-other-version = Aus { $other }; in { $version } nicht erlaubt.
build-violation-chip-code-unavailable = Dieser Code ist für diesen Chip nicht verfügbar.
build-violation-too-many-copies-of-chip = { $used ->
    [one] 1 Kopie ist installiert; das Limit beträgt { $limit }.
   *[other] { $used } Kopien sind installiert; das Limit beträgt { $limit }.
}
build-violation-too-many-navi-chips = { $used ->
    [one] Der Ordner enthält 1 Navi-Chip; das Limit beträgt { $limit }.
   *[other] Der Ordner enthält { $used } Navi-Chips; das Limit beträgt { $limit }.
}
build-violation-too-many-mega-chips = { $used ->
    [one] Der Ordner enthält 1 Mega-Chip; das Limit beträgt { $limit }.
   *[other] Der Ordner enthält { $used } Mega-Chips; das Limit beträgt { $limit }.
}
build-violation-too-many-giga-chips = { $used ->
    [one] Der Ordner enthält 1 Giga-Chip; das Limit beträgt { $limit }.
   *[other] Der Ordner enthält { $used } Giga-Chips; das Limit beträgt { $limit }.
}
build-violation-too-many-dark-chips = { $used ->
    [one] Der Ordner enthält 1 Dark-Chip; das Limit beträgt { $limit }.
   *[other] Der Ordner enthält { $used } Dark-Chips; das Limit beträgt { $limit }.
}
build-violation-regular-chip-exceeds-memory = Der Reg-Chip belegt { $used }MB; das Limit beträgt { $limit }MB.
build-violation-tag-chips-exceed-memory = Die Tag-Chips belegen { $used }MB; das Limit beträgt { $limit }MB.
build-violation-navicust-invalid-shape-reason = Mit einer ungültigen Form im Raster platziert.
save-edit-sort = Sortieren
save-edit-clear = Alle löschen
folder-sort-id = ID
folder-sort-name = Name
folder-sort-code = Code
folder-sort-attack = Angriff
folder-sort-ap = AP
folder-sort-element = Element
folder-sort-mb = MB
folder-sort-hp = HP
folder-sort-sp = SP
navi-base-hp = HP
navi-buster-attack = Angriff
navi-buster-rapid = Rapid
navi-buster-charge = Charge
navicust-edit-grid = NaviCust
navicust-edit-rotate = Drehen
navicust-edit-compress = Komprimieren
navicust-edit-uncompress = Dekomprimieren
navicust-board = Feld
navicust-command-line = Befehlslinie
navicust-plus-part = Plus-Teil
navicust-out-of-bounds = Außerhalb
navicust-color = Farbe
navicust-size = Größe
navicust-in-hand = In der Hand
navicust-put-away = Weglegen
navicust-click-to-put-away = Zum Weglegen klicken
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = Name
patch-card-sort-mb = MB
patch-card4-none = Keine
mod-card-max-hp = Max. HP +{ $amount }
mod-card-buster-attack = Buster-Angriff { $level }
mod-card-b-button = B-Taste: { $shot }
mod-card-b-charge = B aufgeladen: { $shot }
mod-card-b-left = B + ←: { $shot }
mod-card-custom = Custom +{ $amount }
mod-card-mega-folder = Mega Chips +{ $amount }
mod-card-giga-folder = Giga Chips +{ $amount }
mod-card-triple-supporter = Triple Supporter
mod-card-full-synchro = Full Synchro
mod-card-all-guard = All Guard
mod-card-panel-step = { $panel ->
    [broken] Schritt: zerstörtes Panel
    [cracked] Schritt: rissiges Panel
    [metal] Schritt: Metallpanel
   *[holy] Schritt: heiliges Panel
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
    [red] Roter MegaMan
    [yellow] Gelber MegaMan
    [white] Weißer MegaMan
   *[green] Grüner MegaMan
}
mod-card-pet-menu = { $color ->
    [blue] PET-Menü: Blau
    [pink] PET-Menü: Rosa
    [green] PET-Menü: Grün
   *[black] PET-Menü: Schwarz
}
mod-card-shot = { $shot ->
    [zap-ring] Zap Ring
    [water-gun] Wasserpistole
    [flower] Blume
    [reflect] Reflektor
    [guts-machine-gun] Guts Machine Gun
    [trap] Zufälliger Fallen-Chip
    [cracked-panel] Rissiges Panel
    [poison-panel] Giftpanel
    [grass-panel] Graspanel
   *[ice-panel] Eispanel
}
mod-card-bug = { $bug ->
    [confused] Startet den Kampf verwirrt
    [auto-move] Bewegt sich von selbst nach vorn
    [hp] HP-Bug
    [custom-hp] Custom-HP-Bug
    [custom-less] Custom −1
   *[poison-step] Schritt: Giftpanel
}
auto-battle-data-secondary-standard-chips = Standard Chips (sekundär)
auto-battle-data-standard-chips = Standard Chips
auto-battle-data-mega-chips = Mega Chips
auto-battle-data-giga-chip = Giga Chip
auto-battle-data-combos = Kombos
auto-battle-data-program-advance = Program Advance
auto-battle-data-edit-used = Verwendet
auto-battle-data-edit-secondary = Sek.
save-tab-program-deck = Program Deck
save-tab-party = Party
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = Slot-in { $max }MB
party-partners = Partner
party-in-party = Schon dabei
party-free = Frei
party-needs-slots = { $count ->
    [one] Braucht { $count } Platz
   *[other] Braucht { $count } Plätze
}
bn5ds-leader = Anführer
bn5ds-team-none = (keiner)
bn5ds-chip-attack = Chip
bn5ds-partycust-empty = Keine Programme
build-violation-partycust-gauge = { $used ->
    [one] Die Customizer-Leiste belegt 1 Block; das Limit beträgt { $limit }.
   *[other] Die Customizer-Leiste belegt { $used } Blöcke; das Limit beträgt { $limit }.
}
build-violation-partycust-gauge-with-program = { $cost ->
    [one] Dieses Programm belegt 1 Block; insgesamt sind es { $used }; das Limit beträgt { $limit }.
   *[other] Dieses Programm belegt { $cost } Blöcke; insgesamt sind es { $used }; das Limit beträgt { $limit }.
}
build-violation-partycust-copies = { $used ->
    [one] 1 Kopie ausgerüstet; das Limit beträgt { $limit }.
   *[other] { $used } Kopien ausgerüstet; das Limit beträgt { $limit }.
}
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = Spiel auswählen
play-saves-count = { $count ->
    [one] 1 Speicherstand
   *[other] { $count } Speicherstände
}
play-no-rom = Keine ROM gefunden
play-patch = Patch
play-version = Version
play-solo = Allein spielen
save-error-empty = Gib einen Namen ein.
save-error-invalid = Dieser Name ist nicht möglich.
save-error-exists = Es gibt schon einen Speicherstand mit diesem Namen.
save-error-failed = Das hat nicht geklappt: { $error }
hint-move = Bewegen
hint-choose = Auswählen
hint-back = Zurück
hint-close = Schließen
hint-cancel = Abbrechen
hint-game = Spiel auswählen
hint-tab = Tab wechseln
hint-copy = Kopieren
session-resume = Weiter
session-quit = Spiel beenden
session-failed = Das Spiel konnte nicht starten
session-failed-close = OK
hint-menu = Menü
replay-seek = Spulen
replay-controls = Steuerung
replay-key-space = Leertaste
replay-stop = Wiedergabe beenden
replay-missing-rom = Ein benötigtes Spiel fehlt in deiner Bibliothek.
hint-setting = Einstellung ändern
lobby-is-ready = Bereit
lobby-not-ready = Nicht bereit
lobby-code-label = Link-Code
lobby-send-code = Schick ihn deinem Gegner.
lobby-copy = Kopieren
lobby-copied = Kopiert
lobby-match = Match
lobby-link = Verbindung
lobby-not-connected = Nicht verbunden
lobby-on = An
lobby-off = Aus
hint-drop = Ablegen
hint-place = Platzieren
hint-replace = Ersetzen
hint-regular = Regulär
hint-tag = Tag
hint-reorder = Verschieben
hint-remove = Entfernen
hint-pick-up = Aufnehmen
hint-put-in = Einsetzen
hint-take = Nehmen
hint-add = Hinzufügen
edit-navi = Navi
edit-search = Suchen…
edit-card-installed = Installiert
edit-card-needs = Braucht { $mb }MB
edit-library = Bibliothek
edit-cards = Karten
edit-not-legal = Dieser Build verstößt gegen die Regeln des Spiels.
edit-other-versions = Chips anderer Versionen zeigen
edit-cant-save = Speichern nicht möglich: { $problem }
edit-save-anyway-title = Dieser Build verstößt gegen die Regeln des Spiels. Trotzdem speichern?
edit-save-anyway-body = In einem Match erfährt dein Gegner, dass dein Setup ungültig ist, und kann den Grund sehen.
edit-save-anyway = Trotzdem speichern
edit-no-regular = Dieses Spiel hat keinen regulären Chip.
edit-no-tag = Dieses Spiel hat keine Tag-Chips.
edit-tag-not-regular = Ein Tag-Chip kann nicht der reguläre Chip sein.
edit-regular-not-tag = Der reguläre Chip kann kein Tag-Chip sein.
edit-navicust-full = Der NaviCust ist voll.
edit-folder-full = Der Ordner ist voll.
edit-add-chips = Chips hinzufügen
edit-no-chips-found = Keine Chips gefunden.
edit-no-cards-found = Keine Karten gefunden.
edit-no-programs-found = Keine Programme gefunden.
edit-all = Alle
edit-part-doesnt-fit = Das passt dort nicht hin.
edit-not-saved = Der Spielstand wurde nicht gespeichert: { $error }
edit-discard-title = Änderungen verwerfen?
edit-discard = Verwerfen
edit-keep-editing = Weiter bearbeiten
hint-switch = Ein/Aus
hint-count = Zählen
hint-type-count = Anzahl eingeben
hint-zero = Null
edit-slot = Platz
edit-effects = Effekte
edit-bugs = Bugs
edit-slots = Plätze
edit-empty = Leer
edit-up = Hoch
edit-down = Runter
edit-cost = Kosten
edit-programs = Programme
edit-solid-parts = Solide Teile
edit-plus-parts = Plus-Teile
edit-file = Datei
edit-armor = Rüstung
edit-style = Style
edit-style-off-color = Zu viele Teile in fremder Farbe
edit-ex-code = EX-Code
edit-ex-code-none = Keiner
edit-part-copies = Seine anderen Kopien würden so komprimiert nicht passen.
navicust-bug = { $bug ->
    [movement] Bewegungs-Bug
    [hp] HP-Bug
    [custom-hp] Custom-HP-Bug
    [panel] Panel-Bug
    [buster] Buster-Bug
    [shot] B-Schuss-Bug
    [gauge] Langsame Custom-Leiste
    [encounters] Mehr Begegnungen
    [support] Kein Hilfs-Navi
    [result] Nur Zenny
    [auto-chips] Chips werden sofort benutzt
    [poison-step] Schritte hinterlassen Giftpanels
    [half-hp] HP halbiert
   *[custom] Custom −{ $amount }
}
replays-chart-none = Für diese Wiederholung gibt es kein KP-Diagramm.
link-connection = Verbindung
link-jitter = Jitter
link-seat = Platz
link-round-trip = Umlaufzeit
link-rollback = Rollback-Tiefe
link-speed = Tempo
