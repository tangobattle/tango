# Everything Tango says, in this language.

# Endonym for this locale; shown in the language picker.
LANGUAGE = Nederlands
window-title = Tango
    .running = Tango (actief)
# Tooltip on the top bar's close button (fullscreen only).
window-quit = Tango afsluiten
crash =
    Oepsie woepsie! Tango is een fout tegengekomen en is gecrasht!

    Bij het rapporteren van deze crash, gaarne het volgende logboekbestand toe te voegen:

    { $path }
crash-no-log =
    Oepsie woepsie! Tango is stukkie wukkie!

    { $error }
discord-presence-looking = Op zoek naar een spel
discord-presence-in-single-player = In de singleplayer
discord-presence-in-lobby = In de lobby
discord-presence-in-progress = Spel gaande
# === translations ===
tab-play = Spelen
tab-replays = Herhalingen
tab-patches = Patches
tab-settings = Instellingen
play-no-game = Geen spel geselecteerd
save-actions = Save-acties
save-open-folder = Map openen
save-duplicate = Dupliceren
save-rename = Hernoemen
save-delete = Verwijderen
save-rename-confirm = Hernoemen
save-delete-confirm = Verwijderen
save-action-cancel = Annuleren
save-delete-prompt = { $name } verwijderen?
save-name-placeholder = Nieuwe naam
save-new = Nieuwe save
save-new-confirm = Aanmaken
save-template-default = (standaard)
empty-scanning-title = Bibliotheek scannen…
empty-scanning-body = ROMs, saves en patches worden gelezen.
empty-no-roms-title = Geen ROMs gevonden
empty-no-roms-body = Plaats je Battle Network / Rockman EXE .gba-bestanden in:
empty-no-saves-title = Geen saves voor dit spel
empty-no-saves-body = Plaats een .sav voor dit spel in:
empty-no-saves-body-web = Voeg een .sav voor dit spel toe.
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = mislukt
play-no-patch = Geen patch
play-version-placeholder = —
play-link-code = Link code (laat leeg voor een willekeurige)
play-training = Training
training-opponent-view = Tegenstanderweergave
opponent-view-off = Uit
opponent-view-picture-in-picture = Beeld-in-beeld
opponent-view-stack-horizontally = Horizontaal stapelen
opponent-view-stack-vertically = Verticaal stapelen
training-swap = Van kant wisselen
play-fight = Vechten!
play-cancel = Annuleren
play-status-connecting = Verbinden met matchmakingserver…
play-status-direct-connecting = Verbinden met tegenstander…
play-status-waiting-opponent = Wachten op tegenstander…
play-status-negotiating = Onderhandelen…
play-status-failed = Verbinding mislukt
play-status-signaling-version-too-old = Deze versie van Tango is te oud om online te spelen. Werk Tango bij.
play-status-signaling-version-too-new = De matchmakingserver is verouderd voor deze versie van Tango.
play-status-signaling-rejected = De matchmakingserver heeft de verbinding geweigerd: { $reason }
play-status-signaling-unreachable = Kon de matchmakingserver niet bereiken: { $error }
play-status-signaling-failed = Matchmaking mislukt: { $error }
play-status-peer-connection-failed = Kon geen verbinding maken met de andere speler: { $error }
play-status-negotiate-expected-hello = De andere speler heeft de verwachte handshake niet verzonden.
play-status-negotiate-version-too-old = De andere speler gebruikt een oudere versie van Tango.
play-status-negotiate-version-too-new = De andere speler gebruikt een nieuwere versie van Tango.
play-status-negotiate-failed = Er is een fout opgetreden tijdens de onderhandeling: { $error }
lobby-waiting = Wachten…
lobby-no-game = (geen spel gekozen)
lobby-latency = Ping: { $ms } ms
lobby-latency-direct = Ping (direct): { $ms } ms
lobby-latency-relayed = Ping (via relay): { $ms } ms
lobby-direct-host = Hosten op UDP-poort: { $port }
lobby-direct-connect = Verbinden via UDP: { $target }
lobby-handshake = Instellingen uitwisselen…
lobby-match-type = Matchtype
lobby-frame-delay-suggest = Voorstellen op basis van ping
lobby-no-match-types = (geen matchtypes voor dit spel)
lobby-pick-game-first = Kies eerst een spel
lobby-compat-ok = Compatibel — klaar om te spelen.
lobby-compat-missing-game = Een kant heeft geen spel gekozen.
lobby-compat-missing-rom = Spel of patch is niet aan beide kanten geïnstalleerd.
lobby-compat-fetching-patch = Patch voor deze match downloaden…
lobby-compat-fetching-patch-progress = Patch voor deze match downloaden… { $percent }%
lobby-compat-patch-failed = Kon de patch voor deze match niet downloaden
lobby-compat-version-mismatch = Spelversies komen niet overeen (verschillende patch / ROM).
lobby-compat-sim-too-old = De netplay van dit spel is gewijzigd sinds de Tango-versie van je tegenstander — hij moet bijwerken.
lobby-compat-sim-too-new = De netplay van dit spel is gewijzigd sinds jouw Tango-versie — je moet bijwerken.
lobby-compat-match-mismatch = Matchtype komt niet overeen.
lobby-game-mismatch = De spellen komen niet overeen
lobby-game-mismatch-theirs = Je tegenstander speelt { $game }.
lobby-ready = Klaar
lobby-unready = Niet klaar
lobby-match-starting = Starten…
lobby-blind-mine = Opzet verbergen
lobby-blind-peer-on = Tegenstander verbergt zijn opzet.
lobby-blind-self-on = Je verbergt je opzet.
session-opponent = Opzet van tegenstander
session-self = Mijn opzet
session-dock-self = Mijn opzet vastzetten
session-dock-opponent = Opzet van tegenstander vastzetten
session-build-warning-title = De tegenstander heeft een ongeldige opzet
session-build-warning-show-violations = Overtredingen bekijken
session-build-warning-hide-violations = Overtredingen verbergen
session-stat-skew = Afwijking
# Reconnect / data folder / save-view tabs
session-stat-lead = Voorsprong
session-results-victory = Overwinning!
session-results-defeat = Nederlaag
session-results-draw = Gelijkspel
session-results-no-contest = Match beëindigd
session-results-disconnected = Tegenstander heeft de verbinding verbroken
session-results-no-rounds = De match eindigde voordat een ronde was beslist.
session-results-vs = tegen { $nickname }
session-results-you = Jij
session-results-round = Ronde { $number }
session-results-draws = { $count ->
    [one] 1 ronde eindigde in gelijkspel
   *[other] { $count } rondes eindigden in gelijkspel
}
session-results-watch-replay = Replay bekijken
session-results-done = Klaar
save-copy = Kopiëren
copied = Gekopieerd!
# Patch card editor
save-empty = Deze save heeft geen gegevens voor deze weergave.
replays-filter-all-games = Alle spellen
replays-filter-any-time = Elk moment
replays-filter-past-day = Afgelopen 24 uur
replays-filter-past-week = Afgelopen week
replays-filter-past-month = Afgelopen maand
replays-filter-past-year = Afgelopen jaar
replays-filter-search-placeholder = Replays zoeken…
replays-analyzing = Replay analyseren…
replays-show-incomplete = Onvolledige tonen
replays-direct-marker = (direct)
replays-watch = Bekijken
replays-export = Exporteren
replays-export-progress = Renderen…
replays-export-cancel = Annuleren
replays-export-cancelling = Annuleren…
replays-export-success = Renderen voltooid.
replays-export-error = Renderen mislukt: { $error }
replays-export-no-ffmpeg = ffmpeg is nodig. Installeer het en probeer het opnieuw.
replays-export-no-rounds = geen rondes geselecteerd om te exporteren
replays-export-open = Open
replays-export-scale = Schaal
replays-export-scale-raw = onbewerkt
replays-export-twosided = Tweezijdig
replays-export-rounds = Rondes:
replays-export-setup = Voorbereiding
replays-export-rounds-analyzing = Rondes: match analyseren…
replays-export-save-as = Opslaan als…
playback-close = Sluiten
playback-play = Afspelen
playback-pause = Pauzeren
playback-next-frame = Volgend beeld
playback-speed = Snelheid
playback-speed-custom-screen = 2× tijdens een van beide Custom-schermen
playback-input-display = Invoerweergave (I)
playback-clip-start = Clipbegin markeren
playback-clip-end = Clipeinde markeren
playback-clip-clear = Clipmarkeringen wissen
playback-clip-export = Clip exporteren
playback-disconnect = Verbreken
playback-disconnect-prompt = Verbinding met deze wedstrijd verbreken?
playback-disconnect-detail = Je beëindigt hiermee de wedstrijd met je tegenstander.
playback-cancel = Annuleren
playback-reconnecting = Verbinding verbroken
playback-reconnecting-detail = Opnieuw verbinden…
playback-priming-match = Wedstrijd starten…
playback-priming-match-detail = Beide spellen worden opgestart tot hun gevecht.
playback-priming-peer = Wachten op je tegenstander…
playback-priming-peer-detail = Hun spel is nog aan het opstarten.
playback-priming-replay = Herhaling starten…
playback-priming-replay-detail = De spellen worden opgestart tot hun gevecht.
playback-priming-elapsed = { $secs } s
replays-select-prompt = Selecteer een herhaling.
replays-streamer-hidden = HP- en chipgeschiedenis verborgen in streamermodus.
replays-streamer-show = Tonen
replays-queue-add = Aan wachtrij toevoegen
replays-queue-count = { $n } in wachtrij
replays-queue-play = Wachtrij afspelen
replays-queue-clear = Wachtrij wissen
replays-queue-missing = Herhalingsbestand ontbreekt
replays-queue-up-next = { $n } volgt
playback-queue-autoplay = Volgende in wachtrij automatisch afspelen
replays-scanning = Herhalingen scannen…
play-opponent = Tegenstander
replays-round-count = { $count ->
    [one] 1 ronde
   *[other] { $count } rondes
}
replays-incomplete = onvolledig
play-you = Jij
patches-refresh = Vernieuwen
patches-refreshing = Bezig met vernieuwen…
patches-refresh-failed = Vernieuwen mislukt: { $error }
patches-install = Installeren
patches-uninstall = Verwijderen
patches-installed = Geïnstalleerd
patches-cancel = Download annuleren
replays-patch-downloading = Patch van deze herhaling downloaden…
replays-patch-downloading-progress = Patch van deze herhaling downloaden… { $percent }%
replays-patch-download-failed = Kon de patch van deze herhaling niet downloaden
replays-watch-in-lobby = Verlaat de lobby om een replay te bekijken.
patches-downloading = Downloaden…
patches-downloading-progress = Downloaden… { $percent }%
patches-download-failed = Download mislukt
patches-retry = Opnieuw proberen
patches-reveal-package = Pakket tonen
patches-open-folder = Map openen
patches-favorite = Favoriet
patches-unfavorite = Favoriet verwijderen
patches-search-placeholder = Patches zoeken…
patches-filter-all = Alle
patches-filter-installed = Geïnstalleerd
patches-filter-available = Beschikbaar
patches-select-prompt = Selecteer een patch.
patches-scanning = Patches scannen…
patches-readme-placeholder = Deze patch heeft geen README.
patches-details-authors = Auteurs:
patches-details-license = Licentie:
    .all-rights-reserved = Alle rechten voorbehouden
patches-details-source = Website:
patches-details-games = Ondersteunde spellen:
patches-netplay-compatibility = Netplay-compatibiliteit:
patches-netplay-isolated = Alleen deze versie
patches-netplay-vanilla = Speelt met het ongepatchte spel
patches-netplay-group = Speelt met: { $group }
settings-section-general = Algemeen
settings-section-graphics = Beeld
settings-section-netplay = Netplay
settings-section-audio = Geluid
settings-volume = Volume
settings-nickname = Gebruikersnaam
settings-language = Taal
settings-streamer-mode = Streamermodus
settings-section-about = Info
settings-about-made-with = Gemaakt met
settings-about-show = Credits en licenties
about-credits = Credits
about-credits-note = Wie Tango heeft gemaakt
about-font = Lettertype
about-no-license = Geen licentie vermeld
about-no-license-file = Het pakket bevat geen licentiebestand. De licentie is de hierboven genoemde.
settings-section-input = Besturing
settings-input-press-key = Druk op een toets
settings-input-press-button = Druk op een knop
settings-input-add-key = Toets toevoegen
settings-input-add-button = Knop toevoegen
settings-input-remove = { $input } verwijderen
settings-input-reset = Besturing herstellen
settings-input-keyboard = Toetsenbord
settings-input-controller = Controller
input-key-move = Verplaatsen
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = Start
input-key-select = Select
input-key-mic = In de microfoon blazen
input-key-speed-up = Versnellen
input-key-setups = Opzetten tonen
input-gamepad-south = Onderste knop
input-gamepad-east = Rechterknop
input-gamepad-west = Linkerknop
input-gamepad-north = Bovenste knop
input-gamepad-dpad = D-pad { $arrow }
input-gamepad-left-stick = L-stick { $arrow }
input-gamepad-right-stick = R-stick { $arrow }
input-gamepad-touchpad = Touchpad
settings-theme = Thema
settings-theme-dark = Donker
settings-theme-light = Licht
settings-accent = Accentkleur
settings-accent-tango-green = Tango-groen
settings-accent-megaman-blue = MegaMan-blauw
settings-accent-protoman-red = ProtoMan-rood
settings-accent-roll-pink = Roll-roze
settings-accent-gutsman-yellow = GutsMan-geel
settings-accent-bass-purple = Bass-paars
settings-group-patches = Patches
settings-matchmaking-endpoint = Eindpunt matchmaking
settings-data-folder = Gegevensmap
settings-data-folder-change = Wijzigen…
settings-files = Bestanden
files-add = Bestanden toevoegen…
files-download = Downloaden
files-added = Toegevoegd. ROMs: { $roms } · Opslagen: { $saves } · Herhalingen: { $replays }
files-unknown = Geen ROM, opslag of herhaling: { $count }
welcome-step-roms-description-web = Kies je Battle Network / Rockman EXE ROMs (.gba, .nds). Deze browser bewaart ze.
welcome-step-roms-description-mobile = Kies je Battle Network / Rockman EXE ROMs (.gba, .nds). Tango bewaart van elk een kopie.
settings-patch-repo = Patches repository
settings-enable-patch-autoupdate = Autoupdate inschakelen
settings-allow-prerelease-upgrades = Prereleases meenemen bij update-controle
settings-netplay-frame-delay = Framevertraging
settings-use-relay = Relayserver gebruiken
settings-use-relay-auto = Automatisch
settings-use-relay-always = Altijd
settings-use-relay-never = Nooit
settings-window-size = Venstergrootte
settings-fullscreen = Volledig scherm
settings-video-filter = Videofilter
    .null = Geen
    .hq2x = hq2x
    .hq3x = hq3x
    .hq4x = hq4x
    .mmpx = MMPX
settings-ui-scale = UI-schaal
settings-fractional-scaling = Fractionele schaling
settings-ds-screen-stacking = Schikking
settings-ds-screen-stacking-horizontal = Horizontaal
settings-ds-screen-stacking-vertical = Verticaal
settings-ds-screen-stacking-primary-only = Alleen primair scherm
settings-ds-primary-screen = Primair scherm
settings-ds-primary-screen-upper = Bovenste scherm
settings-ds-primary-screen-touch = Aanraakscherm
settings-hide-emulator-border = Emulator-rand verbergen
updater-latest-version = Nieuwste versie: { $version }
updater-checking = Controleren op updates…
updater-available = Tango v{ $version } is beschikbaar.
updater-update-now = Nu bijwerken
updater-not-now = Niet nu
updater-up-to-date = v{ $version } (actueel)
updater-updating = Bijwerken naar Tango v{ $version }…
updater-failed = Bijwerken naar Tango v{ $version } is mislukt.
welcome-title = Welkom bij Tango!
welcome-subtitle = Nog een paar stappen voor je kunt beginnen met spelen.
welcome-continue = Ik ben klaar!
welcome-step-roms = Voeg je ROMs toe
welcome-step-roms-description = Plaats je Battle Network / Rockman EXE .gba-bestanden in:
welcome-step-roms-detected = { $count } ROMs gedetecteerd.
welcome-step-nickname = Stel je bijnaam in
welcome-step-nickname-description = Je kunt deze altijd wijzigen via Instellingen.
# Auto Battle Data editor
welcome-open-folder = Map openen
welcome-roms-needed = Voeg minstens één ROM toe om door te gaan.
rescan = Opnieuw scannen
save-review = Bekijken
save-tab-navicust = NaviCust
save-tab-folder = Map
save-tab-patch-cards = Patch Cards
save-tab-auto-battle-data = Auto Battle Data
save-file = Bestand { $num }
folder-group = Groeperen per chip
folder-group-short = Groeperen
save-copy-image = Als afbeelding kopiëren
save-edit = Bewerken
save-edit-save = Opslaan
save-edit-cancel = Annuleren
folder-edit-folder = Map
folder-class-standard = Standaard
folder-count-chips = Chips
folder-count-navi = Navi
folder-count-mega = Mega
folder-count-giga = Giga
folder-count-dark = Dark
folder-count-regular = Reg
folder-count-tag = Tag
folder-count-run = MB
folder-count-slot-in = Slot-in
build-chip-unknown = Chip nr. { $id }
build-patch-card-unknown = Patch Card nr. { $id }
build-navicust-part-unknown = NaviCust-onderdeel nr. { $id }
build-violation-navicust-materialization = Het gematerialiseerde NaviCust-raster komt niet overeen met de geïnstalleerde onderdelen.
build-violation-chip-illegal-for-program-deck = Geen geldige programma-chip voor dit deckvak.
build-violation-program-deck-exceeds-memory = Het bedrade deck gebruikt { $used }MB; de capaciteit is { $limit }MB.
build-violation-slot-in-chip-exceeds-memory = Deze SLOT IN-chip gebruikt { $used }MB; de limiet is { $limit }MB.
build-violation-program-deck-missing-navi = Het programmadeck heeft geen geldige Navi-chip.
build-violation = { $subject }: { $reason }
build-violation-patch-cards-exceed-memory = Totaal Patch Card-geheugen: { $used }MB; de limiet is { $limit }MB.
build-violation-patch-card4-wrong-slot-reason = Geïnstalleerd in Mod Card-slot { $actual_slot }; hoort in { $expected_slot }.
build-violation-patch-card4-not-in-catalog-reason = Mod Card-slot { $actual_slot } staat niet in de catalogus van dit spel.
build-violation-folder-not-full = { $required ->
    [one] De map bevat { $used } van de vereiste 1 chip.
   *[other] De map bevat { $used } van de vereiste { $required } chips.
}
build-violation-chip-illegal-for-game = Niet in deze uitgave van het spel.
build-violation-chip-other-version = Uit { $other }; niet toegestaan in { $version }.
build-violation-chip-code-unavailable = Deze code is niet beschikbaar voor deze chip.
build-violation-too-many-copies-of-chip = { $used ->
    [one] Er is 1 exemplaar geïnstalleerd; de limiet is { $limit }.
   *[other] Er zijn { $used } exemplaren geïnstalleerd; de limiet is { $limit }.
}
build-violation-too-many-navi-chips = { $used ->
    [one] De map bevat 1 Navi-chip; de limiet is { $limit }.
   *[other] De map bevat { $used } Navi-chips; de limiet is { $limit }.
}
build-violation-too-many-mega-chips = { $used ->
    [one] De map bevat 1 Mega-chip; de limiet is { $limit }.
   *[other] De map bevat { $used } Mega-chips; de limiet is { $limit }.
}
build-violation-too-many-giga-chips = { $used ->
    [one] De map bevat 1 Giga-chip; de limiet is { $limit }.
   *[other] De map bevat { $used } Giga-chips; de limiet is { $limit }.
}
build-violation-too-many-dark-chips = { $used ->
    [one] De map bevat 1 Dark-chip; de limiet is { $limit }.
   *[other] De map bevat { $used } Dark-chips; de limiet is { $limit }.
}
build-violation-regular-chip-exceeds-memory = De Reg-chip gebruikt { $used }MB; de limiet is { $limit }MB.
build-violation-tag-chips-exceed-memory = De Tag-chips gebruiken { $used }MB; de limiet is { $limit }MB.
build-violation-navicust-invalid-shape-reason = Met een ongeldige vorm op het raster geplaatst.
save-edit-sort = Sorteren
save-edit-clear = Alles wissen
folder-sort-id = ID
folder-sort-name = Naam
folder-sort-code = Code
folder-sort-attack = Aanval
folder-sort-ap = AP
folder-sort-element = Element
folder-sort-mb = MB
folder-sort-hp = HP
folder-sort-sp = SP
navi-base-hp = HP
navi-buster-attack = Aanval
navi-buster-rapid = Rapid
navi-buster-charge = Charge
navicust-edit-grid = NaviCust
navicust-edit-rotate = Draaien
navicust-edit-compress = Comprimeren
navicust-edit-uncompress = Decomprimeren
navicust-board = Bord
navicust-command-line = Commandoregel
navicust-plus-part = Plusonderdeel
navicust-out-of-bounds = Buiten het bord
navicust-color = Kleur
navicust-size = Grootte
navicust-in-hand = In de hand
navicust-put-away = Wegleggen
navicust-click-to-put-away = Klik om weg te leggen
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = Naam
patch-card-sort-mb = MB
patch-card4-none = Geen
mod-card-max-hp = Max. HP +{ $amount }
mod-card-buster-attack = Buster-aanval { $level }
mod-card-b-button = B-knop: { $shot }
mod-card-b-charge = B opgeladen: { $shot }
mod-card-b-left = B + ←: { $shot }
mod-card-custom = Custom +{ $amount }
mod-card-mega-folder = Mega chips +{ $amount }
mod-card-giga-folder = Giga chips +{ $amount }
mod-card-triple-supporter = Triple Supporter
mod-card-full-synchro = Full Synchro
mod-card-all-guard = All Guard
mod-card-panel-step = { $panel ->
    [broken] Stap: kapot paneel
    [cracked] Stap: gebarsten paneel
    [metal] Stap: metalen paneel
   *[holy] Stap: heilig paneel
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
    [red] Rode MegaMan
    [yellow] Gele MegaMan
    [white] Witte MegaMan
   *[green] Groene MegaMan
}
mod-card-pet-menu = { $color ->
    [blue] PET-menu: blauw
    [pink] PET-menu: roze
    [green] PET-menu: groen
   *[black] PET-menu: zwart
}
mod-card-shot = { $shot ->
    [zap-ring] Zap Ring
    [water-gun] Waterpistool
    [flower] Bloem
    [reflect] Weerkaatsing
    [guts-machine-gun] Guts Machine Gun
    [trap] Willekeurige valchip
    [cracked-panel] Gebarsten paneel
    [poison-panel] Gifpaneel
    [grass-panel] Graspaneel
   *[ice-panel] IJspaneel
}
mod-card-bug = { $bug ->
    [confused] Begint het gevecht verward
    [auto-move] Loopt vanzelf naar voren
    [hp] HP-bug
    [custom-hp] Custom-HP-bug
    [custom-less] Custom −1
   *[poison-step] Stap: gifpaneel
}
auto-battle-data-secondary-standard-chips = Standaard chips (secundair)
auto-battle-data-standard-chips = Standaard chips
auto-battle-data-mega-chips = Mega chips
auto-battle-data-giga-chip = Giga chip
auto-battle-data-combos = Combo's
auto-battle-data-program-advance = Program advance
auto-battle-data-edit-used = Gebruikt
auto-battle-data-edit-secondary = Sec.
save-tab-program-deck = Program Deck
save-tab-party = Team
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = Slot-in { $max }MB
party-partners = Partners
party-in-party = Al in het team
party-free = Vrij
party-needs-slots = { $count ->
    [one] Heeft { $count } plek nodig
   *[other] Heeft { $count } plekken nodig
}
bn5ds-leader = Leider
bn5ds-team-none = (geen)
bn5ds-chip-attack = Chip
bn5ds-partycust-empty = Geen programma's
build-violation-partycust-gauge = { $used ->
    [one] De Customizer-meter gebruikt 1 blok; de limiet is { $limit }.
   *[other] De Customizer-meter gebruikt { $used } blokken; de limiet is { $limit }.
}
build-violation-partycust-gauge-with-program = { $cost ->
    [one] Dit programma gebruikt 1 blok; het totaal is { $used }; de limiet is { $limit }.
   *[other] Dit programma gebruikt { $cost } blokken; het totaal is { $used }; de limiet is { $limit }.
}
build-violation-partycust-copies = { $used ->
    [one] 1 exemplaar uitgerust; de limiet is { $limit }.
   *[other] { $used } exemplaren uitgerust; de limiet is { $limit }.
}
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = Kies een spel
play-saves-count = { $count ->
    [one] 1 save
   *[other] { $count } saves
}
play-no-rom = Geen ROM gevonden
play-patch = Patch
play-version = Versie
play-solo = Alleen spelen
save-error-empty = Typ een naam.
save-error-invalid = Die naam kan niet worden gebruikt.
save-error-exists = Er is al een save met die naam.
save-error-failed = Dat is niet gelukt: { $error }
hint-move = Verplaatsen
hint-choose = Kiezen
hint-back = Terug
hint-close = Sluiten
hint-cancel = Annuleren
hint-game = Kies een spel
hint-tab = Ander tabblad
hint-copy = Kopiëren
session-resume = Verder
session-quit = Spel afsluiten
session-failed = Het spel kon niet starten
session-failed-close = OK
hint-menu = Menu
replay-seek = Spoelen
replay-controls = Bediening
replay-key-space = Spatie
replay-stop = Stoppen met kijken
replay-missing-rom = Een benodigd spel staat niet in je bibliotheek.
hint-setting = Instelling wijzigen
lobby-is-ready = Klaar
lobby-not-ready = Niet klaar
lobby-code-label = Linkcode
lobby-send-code = Stuur hem naar je tegenstander.
lobby-copy = Kopiëren
lobby-copied = Gekopieerd
lobby-match = Wedstrijd
lobby-link = Verbinding
lobby-not-connected = Niet verbonden
lobby-on = Aan
lobby-off = Uit
hint-drop = Neerleggen
hint-place = Plaatsen
hint-replace = Vervangen
hint-regular = Regular
hint-tag = Tag
hint-reorder = Verplaatsen
hint-remove = Verwijderen
hint-pick-up = Oppakken
hint-put-in = Erin zetten
hint-take = Pakken
hint-add = Toevoegen
edit-navi = Navi
edit-search = Zoeken…
edit-card-installed = Geïnstalleerd
edit-card-needs = Heeft { $mb }MB nodig
edit-library = Bibliotheek
edit-cards = Kaarten
edit-not-legal = Deze build overtreedt de regels van het spel.
edit-other-versions = Chips van andere versies tonen
edit-cant-save = Kan niet opslaan: { $problem }
edit-save-anyway-title = Deze build overtreedt de regels van het spel. Toch opslaan?
edit-save-anyway-body = In een gevecht krijgt je tegenstander te horen dat je opzet ongeldig is en kan die zien waarom.
edit-save-anyway = Toch opslaan
edit-no-regular = Dit spel heeft geen Regular-chip.
edit-no-tag = Dit spel heeft geen Tag-chips.
edit-tag-not-regular = Een Tag-chip kan niet de Regular-chip zijn.
edit-regular-not-tag = De Regular-chip kan geen Tag-chip zijn.
edit-navicust-full = De NaviCust is vol.
edit-folder-full = De map is vol.
edit-add-chips = Chips toevoegen
edit-no-chips-found = Geen chips gevonden.
edit-no-cards-found = Geen kaarten gevonden.
edit-no-programs-found = Geen programma's gevonden.
edit-all = Alle
edit-part-doesnt-fit = Het past daar niet.
edit-not-saved = De save is niet geschreven: { $error }
edit-discard-title = Wijzigingen weggooien?
edit-discard = Weggooien
edit-keep-editing = Verder bewerken
hint-switch = Aan/uit
hint-count = Tellen
hint-type-count = Aantal typen
hint-zero = Nul
edit-slot = Plek
edit-effects = Effecten
edit-bugs = Bugs
edit-slots = Plekken
edit-empty = Leeg
edit-up = Omhoog
edit-down = Omlaag
edit-cost = Kosten
edit-programs = Programma's
edit-solid-parts = Massieve onderdelen
edit-plus-parts = Plusonderdelen
edit-file = Bestand
edit-armor = Pantser
edit-style = Stijl
edit-style-off-color = Te veel onderdelen in een andere kleur
edit-ex-code = EX-code
edit-ex-code-none = Geen
edit-part-copies = De andere exemplaren zouden zo gecomprimeerd niet passen.
navicust-bug = { $bug ->
    [movement] Bewegingsbug
    [hp] HP-bug
    [custom-hp] Custom-HP-bug
    [panel] Paneelbug
    [buster] Busterbug
    [shot] B-schotbug
    [gauge] Trage Custom-meter
    [encounters] Meer ontmoetingen
    [support] Geen hulpnavi
    [result] Alleen Zenny
    [auto-chips] Chips worden meteen gebruikt
    [poison-step] Stappen laten gifpanelen achter
    [half-hp] HP gehalveerd
   *[custom] Custom −{ $amount }
}
replays-chart-none = Geen HP-grafiek voor deze replay.
link-connection = Verbinding
link-jitter = Jitter
link-seat = Plaats
link-round-trip = Rondreistijd
link-rollback = Terugrol-diepte
link-speed = Snelheid
