# Everything Tango says, in this language.

# Window
# Endonym for this locale; shown in the language picker.
LANGUAGE = English
window-title = Tango
# Tooltip on the top bar's close button (fullscreen only).
window-quit = Exit Tango
# Crash handler dialogs (parent process)
crash = Oops, Tango has encountered an error and has crashed!

    When reporting this crash, please include the following log file:

    { $path }
crash-no-log = Oops, Tango has encountered an error and has crashed!

    { $error }
# Discord rich presence
discord-presence-looking = Looking for match
discord-presence-in-single-player = In single player
discord-presence-in-lobby = In lobby
discord-presence-in-progress = Match in progress
# Top-bar tabs
tab-play = Play
tab-replays = Replays
tab-patches = Patches
tab-settings = Settings
# Play selectors
play-no-game = No game selected
# Save management
save-actions = Save actions
save-open-folder = Open folder
save-duplicate = Duplicate
save-rename = Rename
save-delete = Delete
save-rename-confirm = Rename
save-delete-confirm = Delete
save-action-cancel = Cancel
save-delete-prompt = Delete { $name }?
save-name-placeholder = New name
save-new = New save
save-new-confirm = Create
save-template-default = (default)
# Empty-state hints
empty-scanning-title = Scanning your library…
empty-scanning-body = Reading ROMs, saves and patches.
empty-no-roms-title = No game ROMs found
empty-no-roms-body = Drop your Battle Network / Rockman EXE .gba files into:
empty-no-saves-title = No save files for this game
empty-no-saves-body = Drop a .sav for this game into:
empty-no-saves-body-web = Add a .sav for this game.
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = failed
play-no-patch = No patch
play-version-placeholder = —
# Play bottom strip
play-link-code = Link code (leave empty for a random one)
play-training = Training
training-opponent-view = Opponent view
opponent-view-off = Off
opponent-view-picture-in-picture = Picture-in-picture
opponent-view-stack-horizontally = Stack horizontally
opponent-view-stack-vertically = Stack vertically
training-swap = Switch sides
play-fight = Fight
play-cancel = Leave
play-status-connecting = Connecting to matchmaking server…
play-status-direct-connecting = Connecting to opponent…
play-status-waiting-opponent = Waiting for opponent…
play-status-negotiating = Negotiating…
play-status-failed = Connection failed
play-status-signaling-version-too-old = This version of Tango is too old to play online. Please update Tango.
play-status-signaling-version-too-new = The matchmaking server is out of date for this version of Tango.
play-status-signaling-rejected = The matchmaking server refused the connection: { $reason }
play-status-signaling-unreachable = Couldn't reach the matchmaking server: { $error }
play-status-signaling-failed = Matchmaking failed: { $error }
play-status-peer-connection-failed = Couldn't connect to the other player: { $error }
play-status-negotiate-expected-hello = The other player didn't send the expected handshake.
play-status-negotiate-version-too-old = The other player is running an older version of Tango.
play-status-negotiate-version-too-new = The other player is running a newer version of Tango.
play-status-negotiate-failed = An error occurred during negotiation: { $error }
lobby-waiting = Waiting…
lobby-no-game = (no game selected)
lobby-latency = Ping: { $ms } ms
lobby-latency-direct = Ping (direct): { $ms } ms
lobby-latency-relayed = Ping (relayed): { $ms } ms
lobby-direct-host = Hosting on UDP port: { $port }
lobby-direct-connect = Connecting via UDP: { $target }
lobby-handshake = Exchanging settings…
lobby-match-type = Match type
lobby-frame-delay-suggest = Suggest based on ping
lobby-no-match-types = (no match types for this game)
lobby-pick-game-first = Pick a game first
lobby-compat-ok = Compatible — ready to play.
lobby-compat-missing-game = One side hasn't picked a game.
lobby-compat-missing-rom = The other player's game isn't installed here.
lobby-compat-fetching-patch = Downloading the patch for this match…
lobby-compat-fetching-patch-progress = Downloading the patch for this match… { $percent }%
lobby-compat-patch-failed = Couldn't download the patch for this match
lobby-compat-version-mismatch = Game versions don't match (different patch / ROM).
lobby-compat-sim-too-old = This game's netplay changed since your opponent's version of Tango — they need to update.
lobby-compat-sim-too-new = This game's netplay changed since your version of Tango — you need to update.
lobby-compat-match-mismatch = Match type doesn't match.
lobby-game-mismatch = Your games don't match
lobby-game-mismatch-theirs = Your opponent is playing { $game }.
lobby-ready = Ready
lobby-unready = Unready
lobby-match-starting = Starting…
lobby-blind-mine = Blind setup
lobby-blind-peer-on = Opponent is hiding their setup.
lobby-blind-self-on = You are hiding your setup.
session-opponent = Opponent setup
session-self = My setup
session-dock-self = Dock my setup
session-dock-opponent = Dock opponent setup
session-build-warning-title = Opponent has an invalid setup
session-build-warning-show-violations = View violations
session-build-warning-hide-violations = Hide violations
session-stat-skew = Skew
session-stat-lead = Lead
# Post-match results screen
session-results-victory = Victory!
session-results-defeat = Defeat
session-results-draw = Draw
session-results-no-contest = Match ended
session-results-disconnected = Opponent disconnected
session-results-no-rounds = The match ended before a round was decided.
session-results-vs = vs { $nickname }
session-results-you = You
session-results-round = Round { $number }
session-results-draws = { $count ->
    [one] 1 round ended in a draw
   *[other] { $count } rounds ended in a draw
}
session-results-watch-replay = Watch replay
session-results-done = Done
# Folder pane
save-copy = Copy
copied = Copied!
# Common
save-empty = This save has no data for this view.
# Replays
replays-filter-all-games = All games
replays-filter-any-time = Any time
replays-filter-past-day = Past 24 hours
replays-filter-past-week = Past week
replays-filter-past-month = Past month
replays-filter-past-year = Past year
replays-filter-search-placeholder = Search replays…
replays-analyzing = Analyzing replay…
replays-show-incomplete = Show incomplete
replays-direct-marker = (direct)
replays-watch = Watch
replays-export = Render
replays-export-progress = Rendering…
replays-export-cancel = Cancel
replays-export-cancelling = Cancelling…
replays-export-success = Render finished.
replays-export-error = Render failed: { $error }
replays-export-no-ffmpeg = it needs ffmpeg. Install it, then try again.
replays-export-no-rounds = no rounds selected for export
replays-export-open = Open render
replays-export-scale = Scale
replays-export-scale-raw = raw
replays-export-twosided = Two-sided
replays-export-rounds = Rounds:
replays-export-setup = Setup
replays-export-rounds-analyzing = Rounds: analyzing the match…
replays-export-save-as = Save as…
playback-close = Close
playback-play = Play
playback-pause = Pause
playback-next-frame = Next frame
playback-speed = Speed
playback-speed-custom-screen = 2× during either custom screen
playback-input-display = Input display (I)
playback-clip-start = Mark clip start
playback-clip-end = Mark clip end
playback-clip-clear = Clear clip marks
playback-clip-export = Export clip
playback-disconnect = Disconnect
playback-disconnect-prompt = Disconnect from this match?
playback-disconnect-detail = You will end the match with your opponent.
playback-cancel = Cancel
playback-reconnecting = Connection lost
playback-reconnecting-detail = Reconnecting…
playback-priming-match = Starting the match…
playback-priming-match-detail = Booting both games into their battle.
playback-priming-peer = Waiting for your opponent…
playback-priming-peer-detail = Their game is still starting up.
playback-priming-replay = Starting the replay…
playback-priming-replay-detail = Booting the games into their battle.
playback-priming-elapsed = { $secs }s
replays-select-prompt = Select a replay.
replays-streamer-hidden = HP and chip history hidden in streamer mode.
replays-streamer-show = Show
replays-queue-add = Add to queue
replays-queue-count = { $n } queued
replays-queue-play = Play queue
replays-queue-clear = Clear queue
replays-queue-missing = Replay file is gone
replays-queue-up-next = { $n } up next
playback-queue-autoplay = Autoplay next in queue
replays-scanning = Scanning replays…
play-opponent = Opponent
replays-round-count = { $count ->
    [one] 1 round
   *[other] { $count } rounds
}
replays-incomplete = incomplete
play-you = You
# Patches
patches-refresh = Refresh
patches-refreshing = Refreshing…
patches-refresh-failed = Refresh failed: { $error }
patches-install = Install
patches-uninstall = Remove
patches-installed = Installed
patches-cancel = Cancel download
replays-patch-downloading = Downloading this replay's patch…
replays-patch-downloading-progress = Downloading this replay's patch… { $percent }%
replays-patch-download-failed = Couldn't download this replay's patch
replays-watch-in-lobby = Leave the lobby to watch a replay.
patches-downloading = Downloading…
patches-downloading-progress = Downloading… { $percent }%
patches-download-failed = Download failed
patches-retry = Retry
patches-reveal-package = Show package
patches-open-folder = Open folder
patches-favorite = Favorite
patches-unfavorite = Unfavorite
patches-search-placeholder = Search patches…
patches-filter-all = All
patches-filter-installed = Installed
patches-filter-available = Available
patches-select-prompt = Select a patch.
patches-scanning = Scanning patches…
patches-readme-placeholder = This patch has no README.
patches-details-authors = Authors:
patches-details-license = License:
patches-details-source = Source:
patches-details-games = Supported games:
patches-netplay-compatibility = Netplay:
patches-netplay-isolated = This version only
patches-netplay-vanilla = Plays with the unpatched game
patches-netplay-group = Plays with: { $group }
# Settings panel
settings-section-general = General
settings-section-graphics = Graphics
settings-section-netplay = Netplay
settings-section-audio = Audio
settings-volume = Volume
settings-nickname = Nickname
settings-language = Language
settings-streamer-mode = Streamer mode
settings-section-about = About
settings-about-made-with = Made with
settings-about-show = Credits and licenses
about-credits = Credits
about-credits-note = Who made Tango
about-font = Font
about-no-license = No license stated
about-no-license-file = Its package comes with no license file. Its license is the one named above.
settings-section-input = Controls
settings-input-press-key = Press a key
settings-input-press-button = Press a button
settings-input-add-key = Add a key
settings-input-add-button = Add a button
settings-input-remove = Remove { $input }
settings-input-reset = Reset controls
settings-input-keyboard = Keyboard
settings-input-controller = Controller
input-key-move = Move
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = Start
input-key-select = Select
input-key-mic = Blow into mic
input-key-speed-up = Fast-forward
input-key-setups = Show setups
input-gamepad-south = Bottom button
input-gamepad-east = Right button
input-gamepad-west = Left button
input-gamepad-north = Top button
input-gamepad-dpad = D-pad { $arrow }
input-gamepad-left-stick = L stick { $arrow }
input-gamepad-right-stick = R stick { $arrow }
input-gamepad-touchpad = Touchpad
settings-theme = Theme
settings-theme-dark = Dark
settings-theme-light = Light
settings-accent = Accent color
settings-accent-tango-green = Tango Green
settings-accent-megaman-blue = MegaMan Blue
settings-accent-protoman-red = ProtoMan Red
settings-accent-roll-pink = Roll Pink
settings-accent-gutsman-yellow = GutsMan Yellow
settings-accent-bass-purple = Bass Purple
settings-group-patches = Patches
settings-matchmaking-endpoint = Matchmaking endpoint
settings-data-folder = Data folder
settings-data-folder-change = Change…
settings-files = Files
files-add = Add files…
files-download = Download
files-added = Added. ROMs: { $roms } · Saves: { $saves } · Replays: { $replays }
files-unknown = Not a ROM, a save or a replay: { $count }
welcome-step-roms-description-web = Pick your Battle Network / Rockman EXE ROMs (.gba, .nds). This browser keeps them.
welcome-step-roms-description-mobile = Pick your Battle Network / Rockman EXE ROMs (.gba, .nds). Tango keeps a copy of each.
settings-patch-repo = Patches repository
settings-enable-patch-autoupdate = Check for new patches in the background
settings-allow-prerelease-upgrades = Include prereleases when checking for app updates
settings-netplay-frame-delay = Frame delay
settings-use-relay = Use relay server
settings-use-relay-auto = Auto
settings-use-relay-always = Always
settings-use-relay-never = Never
settings-window-size = Window size
settings-fullscreen = Fullscreen
settings-video-filter = Video filter
settings-ui-scale = UI scale
settings-fractional-scaling = Fractional scaling
settings-ds-screen-stacking = Stacking
settings-ds-screen-stacking-horizontal = Horizontal
settings-ds-screen-stacking-vertical = Vertical
settings-ds-screen-stacking-primary-only = Primary screen only
settings-ds-primary-screen = Primary screen
settings-ds-primary-screen-upper = Upper screen
settings-ds-primary-screen-touch = Touch screen
settings-hide-emulator-border = Hide emulator border
updater-latest-version = Latest version: { $version }
updater-checking = Checking for updates…
updater-available = Tango v{ $version } is available.
updater-update-now = Update now
updater-not-now = Not now
updater-up-to-date = v{ $version } (up to date)
updater-updating = Updating to Tango v{ $version }…
updater-failed = Couldn't update to Tango v{ $version }.
# Welcome screen
welcome-title = Welcome to Tango!
welcome-subtitle = There's just a few steps you'll need to complete before you can start playing.
welcome-continue = Continue
welcome-step-roms = Add your ROMs
welcome-step-roms-description = Drop your Battle Network / Rockman EXE .gba files into:
welcome-step-roms-detected = { $count } ROMs detected.
welcome-step-nickname = Set your nickname
welcome-step-nickname-description = You can change this at any time in Settings.
welcome-open-folder = Open ROMs folder
welcome-roms-needed = Add at least one ROM before continuing.
# Common actions
rescan = Rescan
save-review = Review
save-tab-navicust = NaviCust
save-tab-folder = Folder
save-tab-patch-cards = Patch Cards
save-tab-auto-battle-data = Auto Battle Data
save-file = File { $num }
folder-group = Group by chip
folder-group-short = Group
save-copy-image = Copy as image
save-edit = Edit
save-edit-save = Save
save-edit-cancel = Cancel
folder-edit-folder = Folder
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
build-chip-unknown = Chip #{ $id }
build-patch-card-unknown = Patch Card #{ $id }
build-navicust-part-unknown = NaviCust part #{ $id }
build-violation-navicust-materialization = The materialized NaviCust grid does not match its installed pieces.
build-violation-chip-illegal-for-program-deck = Not a legal program chip for this deck slot.
build-violation-program-deck-exceeds-memory = The wired deck uses { $used }MB; its capacity is { $limit }MB.
build-violation-slot-in-chip-exceeds-memory = This SLOT IN chip uses { $used }MB; the limit is { $limit }MB.
build-violation-program-deck-missing-navi = The program deck has no legal Navi chip.
build-violation = { $subject }: { $reason }
build-violation-patch-cards-exceed-memory = Total patch card memory: { $used }MB; the limit is { $limit }MB.
build-violation-patch-card4-wrong-slot-reason = Installed in Mod Card slot { $actual_slot }; belongs in { $expected_slot }.
build-violation-patch-card4-not-in-catalog-reason = Mod Card slot { $actual_slot } is not in this game's catalog.
build-violation-folder-not-full = { $required ->
    [one] Folder contains { $used } of the required 1 chip.
   *[other] Folder contains { $used } of the required { $required } chips.
}
build-violation-chip-illegal-for-game = Not in this release of the game.
build-violation-chip-other-version = From { $other }; not legal in { $version }.
build-violation-chip-code-unavailable = This code is not available for this chip.
build-violation-too-many-copies-of-chip = { $used ->
    [one] 1 copy is installed; the limit is { $limit }.
   *[other] { $used } copies are installed; the limit is { $limit }.
}
build-violation-too-many-navi-chips = { $used ->
    [one] The folder contains 1 Navi chip; the limit is { $limit }.
   *[other] The folder contains { $used } Navi chips; the limit is { $limit }.
}
build-violation-too-many-mega-chips = { $used ->
    [one] The folder contains 1 Mega chip; the limit is { $limit }.
   *[other] The folder contains { $used } Mega chips; the limit is { $limit }.
}
build-violation-too-many-giga-chips = { $used ->
    [one] The folder contains 1 Giga chip; the limit is { $limit }.
   *[other] The folder contains { $used } Giga chips; the limit is { $limit }.
}
build-violation-too-many-dark-chips = { $used ->
    [one] The folder contains 1 Dark chip; the limit is { $limit }.
   *[other] The folder contains { $used } Dark chips; the limit is { $limit }.
}
build-violation-regular-chip-exceeds-memory = The Regular chip uses { $used }MB; the limit is { $limit }MB.
build-violation-tag-chips-exceed-memory = The Tag chips use { $used }MB; the limit is { $limit }MB.
build-violation-navicust-invalid-shape-reason = Placed on grid with invalid shape.
save-edit-sort = Sort
save-edit-clear = Clear all
folder-sort-id = ID
folder-sort-name = ABCDE
folder-sort-code = Code
folder-sort-attack = Attack
folder-sort-ap = AP
folder-sort-element = Element
folder-sort-mb = MB
folder-sort-hp = HP
folder-sort-sp = SP
navi-base-hp = HP
navi-buster-attack = Attack
navi-buster-rapid = Rapid
navi-buster-charge = Charge
navicust-edit-grid = NaviCust
navicust-edit-rotate = Rotate
navicust-edit-compress = Compress
navicust-edit-uncompress = Uncompress
navicust-board = Board
navicust-command-line = Command line
navicust-plus-part = Plus part
navicust-out-of-bounds = Out of bounds
navicust-color = Color
navicust-size = Size
navicust-in-hand = In hand
navicust-put-away = Put away
navicust-click-to-put-away = Click to put away
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = ABCDE
patch-card-sort-mb = MB
patch-card4-none = None
mod-card-max-hp = Max HP +{ $amount }
mod-card-buster-attack = Buster Attack { $level }
mod-card-b-button = B Button { $shot }
mod-card-b-charge = B Charge { $shot }
mod-card-b-left = B + ← { $shot }
mod-card-custom = Custom +{ $amount }
mod-card-mega-folder = Mega Chip +{ $amount }
mod-card-giga-folder = Giga Chip +{ $amount }
mod-card-triple-supporter = Triple Supporter
mod-card-full-synchro = Full Synchro
mod-card-all-guard = All Guard
mod-card-panel-step = { $panel ->
    [broken] Broken Panel Step
    [cracked] Cracked Panel Step
    [metal] Metal Panel Step
   *[holy] Holy Panel Step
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
    [red] Red MegaMan
    [yellow] Yellow MegaMan
    [white] White MegaMan
   *[green] Green MegaMan
}
mod-card-pet-menu = { $color ->
    [blue] Blue PET menu
    [pink] Pink PET menu
    [green] Green PET menu
   *[black] Black PET menu
}
mod-card-shot = { $shot ->
    [zap-ring] Zap Ring
    [water-gun] Water Gun
    [flower] Flower
    [reflect] Reflect
    [guts-machine-gun] Guts Machine Gun
    [trap] Random trap chip
    [cracked-panel] Cracked Panel
    [poison-panel] Poison Panel
    [grass-panel] Grass Panel
   *[ice-panel] Ice Panel
}
mod-card-bug = { $bug ->
    [confused] Start battle Confused
    [auto-move] Auto-move forward
    [hp] HP Bug
    [custom-hp] Custom HP Bug
    [custom-less] Custom −1
   *[poison-step] Poison Panel Step
}
auto-battle-data-secondary-standard-chips = Standard chips (secondary)
auto-battle-data-standard-chips = Standard chips
auto-battle-data-mega-chips = Mega chips
auto-battle-data-giga-chip = Giga chip
auto-battle-data-combos = Combos
auto-battle-data-program-advance = Program advance
auto-battle-data-edit-used = Used
auto-battle-data-edit-secondary = Sec.
save-tab-program-deck = Program Deck
save-tab-party = Party
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = Slot-in { $max }MB
# BN5DS: which of the cartridge's two teams a file plays, named by its
# leader the way the cart's own file select names it. The navi comes off
# the cart, so only the line around it is translated.
party-partners = Partners
party-in-party = In party
party-free = Free
party-needs-slots = { $count ->
    [one] Needs { $count } slot
   *[other] Needs { $count } slots
}
bn5ds-leader = Leader
bn5ds-team-none = (none)
bn5ds-chip-attack = Chip
bn5ds-partycust-empty = No programs
build-violation-partycust-gauge = { $used ->
    [one] Customizer gauge uses 1 block; the limit is { $limit }.
   *[other] Customizer gauge uses { $used } blocks; the limit is { $limit }.
}
build-violation-partycust-gauge-with-program = { $cost ->
    [one] This program uses 1 block; the total is { $used }; the limit is { $limit }.
   *[other] This program uses { $cost } blocks; the total is { $used }; the limit is { $limit }.
}
build-violation-partycust-copies = { $used ->
    [one] 1 copy equipped; the limit is { $limit }.
   *[other] { $used } copies equipped; the limit is { $limit }.
}
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = Choose a game
play-saves-count = { $count ->
    [one] 1 save
   *[other] { $count } saves
}
play-no-rom = No ROM found
play-patch = Patch
play-version = Version
play-solo = Play solo
save-error-empty = Type a name.
save-error-invalid = That name can't be used.
save-error-exists = There is already a save with that name.
save-error-failed = That didn't work: { $error }
hint-move = Move
hint-choose = Choose
hint-back = Back
hint-close = Close
hint-cancel = Cancel
hint-game = Choose a game
hint-tab = Change tab
hint-copy = Copy
session-resume = Resume
session-quit = Quit the game
session-failed = The game didn't start
session-failed-close = OK
hint-menu = Menu
replay-seek = Seek
replay-controls = Controls
replay-key-space = Space
replay-stop = Stop watching
replay-missing-rom = A game it needs isn't in your library.
hint-setting = Change a setting
lobby-is-ready = Ready
lobby-not-ready = Not ready
lobby-code-label = Link code
lobby-send-code = Send it to your opponent.
lobby-copy = Copy
lobby-copied = Copied
lobby-match = Match
lobby-link = Link
lobby-not-connected = Not connected
lobby-on = On
lobby-off = Off
hint-drop = Drop
hint-place = Place
hint-replace = Replace
hint-regular = Regular
hint-tag = Tag
hint-reorder = Move
hint-remove = Remove
hint-pick-up = Pick up
hint-put-in = Put in
hint-take = Take
hint-add = Add
edit-navi = Navi
edit-search = Search…
edit-card-installed = Installed
edit-card-needs = Needs { $mb }MB
edit-library = Library
edit-cards = Cards
edit-not-legal = This build breaks the game's rules.
edit-other-versions = Show other versions' chips
edit-cant-save = Can't save: { $problem }
edit-save-anyway-title = This build breaks the game's rules. Save it anyway?
edit-save-anyway-body = In a match, your opponent is told that your setup is invalid, and can see why.
edit-save-anyway = Save anyway
edit-no-regular = This game has no Regular chip.
edit-no-tag = This game has no Tag chips.
edit-tag-not-regular = A Tag chip can't be the Regular chip.
edit-regular-not-tag = The Regular chip can't be a Tag chip.
edit-navicust-full = The NaviCust is full.
edit-folder-full = The folder is full.
edit-add-chips = Add chips
edit-no-chips-found = No chips found.
edit-no-cards-found = No cards found.
edit-no-programs-found = No programs found.
edit-all = All
edit-part-doesnt-fit = It doesn't fit there.
edit-not-saved = The save wasn't written: { $error }
edit-discard-title = Forget your changes?
edit-discard = Forget them
edit-keep-editing = Keep editing
hint-switch = Turn on/off
hint-count = Count
hint-type-count = Type a count
hint-zero = Zero
edit-slot = Slot
edit-effects = Effects
edit-bugs = Bugs
edit-slots = Slots
edit-empty = Empty
edit-up = Up
edit-down = Down
edit-cost = Cost
edit-programs = Programs
edit-solid-parts = Solid parts
edit-plus-parts = Plus parts
edit-file = File
edit-armor = Armor
edit-style = Style
edit-style-off-color = Too many off-color parts
edit-ex-code = EX Code
edit-ex-code-none = None
edit-part-copies = Its other copies wouldn't fit compressed the same way.
navicust-bug = { $bug ->
    [movement] Movement bug
    [hp] HP bug
    [custom-hp] Custom HP bug
    [panel] Panel bug
    [buster] Buster bug
    [shot] B button shot bug
    [gauge] Slow Custom gauge
    [encounters] More encounters
    [support] No support Navi
    [result] Zenny only
    [auto-chips] Chips used automatically
    [poison-step] Poison panel steps
    [half-hp] HP halved
   *[custom] Custom −{ $amount }
}
replays-chart-none = No HP chart for this replay.
link-connection = Connection
link-jitter = Jitter
link-seat = Seat
link-round-trip = Round trip
link-rollback = Rollback depth
link-speed = Speed
