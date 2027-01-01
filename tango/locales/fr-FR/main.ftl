# Everything Tango says, in this language.

# Endonym for this locale; shown in the language picker.
LANGUAGE = Français
window-title = Tango
    .running = Tango (en cours d'exécution)
# Tooltip on the top bar's close button (fullscreen only).
window-quit = Quitter Tango
crash =
    Oups, Tango a rencontré une erreur et a planté !

    Lorsque vous signalez ce plantage, veuillez inclure le log suivant :

    { $path }
crash-no-log =
    Oups, Tango a rencontré une erreur et a planté !

    { $error }
discord-presence-looking = À la recherche d'un match
discord-presence-in-single-player = En mode solo
discord-presence-in-lobby = Dans un lobby
discord-presence-in-progress = Match en cours
# === translations ===
tab-play = Jouer
tab-replays = Replays
tab-patches = Patches
tab-settings = Paramètres
play-no-game = Aucun jeu sélectionné
save-actions = Actions de sauvegarde
save-open-folder = Ouvrir le dossier
save-duplicate = Dupliquer
save-rename = Renommer
save-delete = Supprimer
save-rename-confirm = Renommer
save-delete-confirm = Supprimer
save-action-cancel = Annuler
save-delete-prompt = Supprimer { $name } ?
save-name-placeholder = Nouveau nom
save-new = Nouvelle sauvegarde
save-new-confirm = Créer
save-template-default = (par défaut)
empty-scanning-title = Analyse de votre bibliothèque…
empty-scanning-body = Lecture des ROMs, sauvegardes et patchs.
empty-no-roms-title = Aucune ROM trouvée
empty-no-roms-body = Placez vos fichiers .gba de Battle Network / Rockman EXE dans :
empty-no-saves-title = Aucune sauvegarde pour ce jeu
empty-no-saves-body = Placez un fichier .sav pour ce jeu dans :
empty-no-saves-body-web = Ajoutez un .sav pour ce jeu.
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = échec
play-no-patch = Aucun patch
play-version-placeholder = —
play-link-code = Code de connexion (laisser vide pour un code aléatoire)
play-training = Entraînement
training-opponent-view = Vue de l'adversaire
opponent-view-off = Désactivé
opponent-view-picture-in-picture = Image dans l'image
opponent-view-stack-horizontally = Empiler horizontalement
opponent-view-stack-vertically = Empiler verticalement
training-swap = Changer de côté
play-fight = Bagarre !
play-cancel = Annuler
play-status-connecting = Connexion au serveur de matchmaking…
play-status-direct-connecting = Connexion à l'adversaire…
play-status-waiting-opponent = En attente de l'adversaire…
play-status-negotiating = Négociation…
play-status-failed = Échec de la connexion
play-status-signaling-version-too-old = Cette version de Tango est trop ancienne pour jouer en ligne. Veuillez mettre à jour Tango.
play-status-signaling-version-too-new = Le serveur de matchmaking est obsolète pour cette version de Tango.
play-status-signaling-rejected = Le serveur de matchmaking a refusé la connexion : { $reason }
play-status-signaling-unreachable = Impossible de joindre le serveur de matchmaking : { $error }
play-status-signaling-failed = Échec du matchmaking : { $error }
play-status-peer-connection-failed = Impossible de se connecter à l'autre joueur : { $error }
play-status-negotiate-expected-hello = L'autre joueur n'a pas envoyé la poignée de main attendue.
play-status-negotiate-version-too-old = L'autre joueur utilise une version plus ancienne de Tango.
play-status-negotiate-version-too-new = L'autre joueur utilise une version plus récente de Tango.
play-status-negotiate-failed = Une erreur s'est produite lors de la négociation : { $error }
lobby-waiting = En attente…
lobby-no-game = (aucun jeu choisi)
lobby-latency = Ping : { $ms } ms
lobby-latency-direct = Ping (direct) : { $ms } ms
lobby-latency-relayed = Ping (relayé) : { $ms } ms
lobby-direct-host = Hébergement sur le port UDP : { $port }
lobby-direct-connect = Connexion via UDP : { $target }
lobby-handshake = Échange des paramètres…
lobby-match-type = Type de match
lobby-frame-delay-suggest = Suggérer selon le ping
lobby-no-match-types = (aucun type de match pour ce jeu)
lobby-pick-game-first = Choisissez d'abord un jeu
lobby-compat-ok = Compatible — prêt à jouer.
lobby-compat-missing-game = Un côté n'a pas choisi de jeu.
lobby-compat-missing-rom = Le jeu ou le patch n'est pas installé des deux côtés.
lobby-compat-fetching-patch = Téléchargement du patch pour ce match…
lobby-compat-fetching-patch-progress = Téléchargement du patch pour ce match… { $percent }%
lobby-compat-patch-failed = Impossible de télécharger le patch pour ce match
lobby-compat-version-mismatch = Les versions du jeu diffèrent (patch / ROM différents).
lobby-compat-sim-too-old = Le netplay de ce jeu a changé depuis la version de Tango de votre adversaire — il doit mettre à jour.
lobby-compat-sim-too-new = Le netplay de ce jeu a changé depuis votre version de Tango — vous devez mettre à jour.
lobby-compat-match-mismatch = Le type de match ne correspond pas.
lobby-game-mismatch = Les jeux ne correspondent pas
lobby-game-mismatch-theirs = Votre adversaire joue à { $game }.
lobby-ready = Prêt
lobby-unready = Pas prêt
lobby-match-starting = Démarrage…
lobby-blind-mine = Cacher ma configuration
lobby-blind-peer-on = L'adversaire cache sa configuration.
lobby-blind-self-on = Vous cachez votre configuration.
session-opponent = Configuration de l'adversaire
session-self = Ma configuration
session-dock-self = Ancrer ma configuration
session-dock-opponent = Ancrer la configuration de l'adversaire
session-build-warning-title = L’adversaire a une configuration non valide
session-build-warning-show-violations = Voir les infractions
session-build-warning-hide-violations = Masquer les infractions
session-stat-skew = Décalage
# Reconnect / data folder / save-view tabs
session-stat-lead = Avance
session-results-victory = Victoire !
session-results-defeat = Défaite
session-results-draw = Égalité
session-results-no-contest = Match terminé
session-results-disconnected = L'adversaire s'est déconnecté
session-results-no-rounds = Le match s'est terminé avant qu'un round ne soit décidé.
session-results-vs = contre { $nickname }
session-results-you = Vous
session-results-round = Round { $number }
session-results-draws = { $count ->
    [one] 1 round s'est terminé par une égalité
   *[other] { $count } rounds se sont terminés par une égalité
}
session-results-watch-replay = Regarder le replay
session-results-done = Terminé
save-copy = Copier
copied = Copié !
# Patch card editor
save-empty = Cette sauvegarde n'a pas de données pour cette vue.
replays-filter-all-games = Tous les jeux
replays-filter-any-time = Toute période
replays-filter-past-day = Dernières 24 heures
replays-filter-past-week = Semaine passée
replays-filter-past-month = Mois passé
replays-filter-past-year = Année passée
replays-filter-search-placeholder = Rechercher des replays…
replays-analyzing = Analyse du replay…
replays-show-incomplete = Afficher incomplets
replays-direct-marker = (direct)
replays-watch = Regarder
replays-export = Exporter
replays-export-progress = Rendu en cours…
replays-export-cancel = Annuler
replays-export-cancelling = Annulation…
replays-export-success = Rendu terminé.
replays-export-error = Échec du rendu: { $error }
replays-export-no-ffmpeg = ffmpeg est nécessaire. Installez-le, puis réessayez.
replays-export-no-rounds = aucun round sélectionné pour l'export
replays-export-open = Ouvrir
replays-export-scale = Échelle
replays-export-scale-raw = brut
replays-export-twosided = Deux côtés
replays-export-rounds = Rounds :
replays-export-setup = Préparation
replays-export-rounds-analyzing = Rounds : analyse du match…
replays-export-save-as = Enregistrer sous…
playback-close = Fermer
playback-play = Lire
playback-pause = Pause
playback-next-frame = Image suivante
playback-speed = Vitesse
playback-speed-custom-screen = 2× pendant l'un ou l'autre écran Custom
playback-input-display = Affichage des entrées (I)
playback-clip-start = Marquer le début du clip
playback-clip-end = Marquer la fin du clip
playback-clip-clear = Effacer les marques du clip
playback-clip-export = Exporter le clip
playback-disconnect = Se déconnecter
playback-disconnect-prompt = Se déconnecter de ce match ?
playback-disconnect-detail = Vous mettrez fin au match avec votre adversaire.
playback-cancel = Annuler
playback-reconnecting = Connexion perdue
playback-reconnecting-detail = Reconnexion…
playback-priming-match = Démarrage du match…
playback-priming-match-detail = Les deux jeux démarrent jusqu'à leur combat.
playback-priming-peer = En attente de votre adversaire…
playback-priming-peer-detail = Son jeu est encore en train de démarrer.
playback-priming-replay = Démarrage du replay…
playback-priming-replay-detail = Les jeux démarrent jusqu'à leur combat.
playback-priming-elapsed = { $secs } s
replays-select-prompt = Sélectionnez un replay.
replays-streamer-hidden = Historique des HP et des puces masqué en mode streamer.
replays-streamer-show = Afficher
replays-queue-add = Ajouter à la file
replays-queue-count = { $n } en file
replays-queue-play = Lire la file
replays-queue-clear = Vider la file
replays-queue-missing = Fichier de replay introuvable
replays-queue-up-next = { $n } à suivre
playback-queue-autoplay = Lecture automatique du suivant dans la file
replays-scanning = Analyse des replays…
play-opponent = Adversaire
replays-round-count = { $count ->
    [one] 1 round
   *[other] { $count } rounds
}
replays-incomplete = incomplet
play-you = Vous-même
patches-refresh = Actualiser
patches-refreshing = Actualisation…
patches-refresh-failed = Échec de l'actualisation : { $error }
patches-install = Installer
patches-uninstall = Supprimer
patches-installed = Installé
patches-cancel = Annuler le téléchargement
replays-patch-downloading = Téléchargement du patch de ce replay…
replays-patch-downloading-progress = Téléchargement du patch de ce replay… { $percent }%
replays-patch-download-failed = Impossible de télécharger le patch de ce replay
replays-watch-in-lobby = Quittez le salon pour regarder un replay.
patches-downloading = Téléchargement…
patches-downloading-progress = Téléchargement… { $percent }%
patches-download-failed = Échec du téléchargement
patches-retry = Réessayer
patches-reveal-package = Afficher le paquet
patches-open-folder = Ouvrir le dossier
patches-favorite = Favori
patches-unfavorite = Retirer des favoris
patches-search-placeholder = Rechercher des patchs…
patches-filter-all = Tous
patches-filter-installed = Installés
patches-filter-available = Disponibles
patches-select-prompt = Sélectionnez un patch.
patches-scanning = Analyse des patchs…
patches-readme-placeholder = Ce patch n'a pas de README.
patches-details-authors = Auteurs :
patches-details-license = Licence :
    .all-rights-reserved = Tous les droits sont réservés
patches-details-source = Site Web :
patches-details-games = Jeux pris en charge :
patches-netplay-compatibility = Compatibilité netplay :
patches-netplay-isolated = Cette version uniquement
patches-netplay-vanilla = Compatible avec le jeu non patché
patches-netplay-group = Compatible avec : { $group }
settings-section-general = Général
settings-section-graphics = Graphismes
settings-section-netplay = Netplay
settings-section-audio = Audio
settings-volume = Volume
settings-nickname = Surnom
settings-language = Langue
settings-streamer-mode = Mode streamer
settings-section-about = À propos
settings-about-made-with = Réalisé avec
settings-about-show = Crédits et licences
about-credits = Crédits
about-credits-note = Qui a créé Tango
about-font = Police
about-no-license = Aucune licence indiquée
about-no-license-file = Le paquet ne contient pas de fichier de licence. Sa licence est celle indiquée ci-dessus.
settings-section-input = Commandes
settings-input-press-key = Appuyez sur une touche
settings-input-press-button = Appuyez sur un bouton
settings-input-add-key = Ajouter une touche
settings-input-add-button = Ajouter un bouton
settings-input-remove = Retirer { $input }
settings-input-reset = Réinitialiser les commandes
settings-input-keyboard = Clavier
settings-input-controller = Manette
input-key-move = Déplacer
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = Start
input-key-select = Select
input-key-mic = Souffler dans le micro
input-key-speed-up = Avance rapide
input-key-setups = Afficher les configurations
input-gamepad-south = Bouton du bas
input-gamepad-east = Bouton de droite
input-gamepad-west = Bouton de gauche
input-gamepad-north = Bouton du haut
input-gamepad-dpad = Croix { $arrow }
input-gamepad-left-stick = Stick G { $arrow }
input-gamepad-right-stick = Stick D { $arrow }
input-gamepad-touchpad = Pavé tactile
settings-theme = Thème
settings-theme-dark = Sombre
settings-theme-light = Clair
settings-accent = Couleur d'accent
settings-accent-tango-green = Vert Tango
settings-accent-megaman-blue = Bleu MegaMan
settings-accent-protoman-red = Rouge ProtoMan
settings-accent-roll-pink = Rose Roll
settings-accent-gutsman-yellow = Jaune GutsMan
settings-accent-bass-purple = Violet Bass
settings-group-patches = Patchs
settings-matchmaking-endpoint = Point d'arrivée de matchmaking
settings-data-folder = Dossier des données
settings-data-folder-change = Changer…
settings-files = Fichiers
files-add = Ajouter des fichiers…
files-download = Télécharger
files-added = Ajoutés. ROMs : { $roms } · Sauvegardes : { $saves } · Replays : { $replays }
files-unknown = Ni ROM, ni sauvegarde, ni replay : { $count }
welcome-step-roms-description-web = Choisissez vos ROMs Battle Network / Rockman EXE (.gba, .nds). Ce navigateur les conserve.
welcome-step-roms-description-mobile = Choisissez vos ROMs Battle Network / Rockman EXE (.gba, .nds). Tango garde une copie de chacune.
settings-patch-repo = Dépôt des patchs
settings-enable-patch-autoupdate = Activer la mise à jour automatique
settings-allow-prerelease-upgrades = Inclure les préversions lors de la vérification
settings-netplay-frame-delay = Délai d'image
settings-use-relay = Utiliser le serveur relais
settings-use-relay-auto = Auto
settings-use-relay-always = Toujours
settings-use-relay-never = Jamais
settings-window-size = Taille de la fenêtre
settings-fullscreen = Plein écran
settings-video-filter = Filtres vidéo
    .null = Aucun
    .hq2x = hq2x
    .hq3x = hq3x
    .hq4x = hq4x
    .mmpx = MMPX
settings-ui-scale = Échelle de l'interface
settings-fractional-scaling = Mise à l'échelle fractionnaire
settings-ds-screen-stacking = Disposition
settings-ds-screen-stacking-horizontal = Horizontale
settings-ds-screen-stacking-vertical = Verticale
settings-ds-screen-stacking-primary-only = Écran principal uniquement
settings-ds-primary-screen = Écran principal
settings-ds-primary-screen-upper = Écran supérieur
settings-ds-primary-screen-touch = Écran tactile
settings-hide-emulator-border = Masquer la bordure de l'émulateur
updater-latest-version = Dernière version: { $version }
updater-checking = Recherche de mises à jour…
updater-available = Tango v{ $version } est disponible.
updater-update-now = Mettre à jour
updater-not-now = Pas maintenant
updater-up-to-date = v{ $version } (à jour)
updater-updating = Mise à jour vers Tango v{ $version }…
updater-failed = Échec de la mise à jour vers Tango v{ $version }.
welcome-title = Bienvenue dans Tango !
welcome-subtitle = Encore quelques étapes avant de pouvoir jouer.
welcome-continue = J'ai terminé !
welcome-step-roms = Ajoutez vos ROMs
welcome-step-roms-description = Placez vos fichiers .gba de Battle Network / Rockman EXE dans :
welcome-step-roms-detected = { $count } ROMs détectées.
welcome-step-nickname = Choisissez votre pseudo
welcome-step-nickname-description = Vous pourrez le changer à tout moment dans les Paramètres.
# Auto Battle Data editor
welcome-open-folder = Ouvrir le dossier
welcome-roms-needed = Ajoutez au moins une ROM pour continuer.
rescan = Réanalyser
save-review = Voir
save-tab-navicust = NaviCust
save-tab-folder = Folder
save-tab-patch-cards = Patch Cards
save-tab-auto-battle-data = Auto Battle Data
save-file = Fichier { $num }
folder-group = Grouper par puce
folder-group-short = Grouper
save-copy-image = Copier en image
save-edit = Modifier
save-edit-save = Enregistrer
save-edit-cancel = Annuler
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
build-chip-unknown = Puce nº { $id }
build-patch-card-unknown = Patch Card nº { $id }
build-navicust-part-unknown = Pièce NaviCust nº { $id }
build-violation-navicust-materialization = La grille NaviCust matérialisée ne correspond pas aux pièces installées.
build-violation-chip-illegal-for-program-deck = Cette puce programme n’est pas autorisée dans cet emplacement.
build-violation-program-deck-exceeds-memory = Le deck câblé utilise { $used }MB ; sa capacité est de { $limit }MB.
build-violation-slot-in-chip-exceeds-memory = Cette puce SLOT IN utilise { $used }MB ; la limite est de { $limit }MB.
build-violation-program-deck-missing-navi = Le deck programme ne contient aucune puce Navi valide.
build-violation = { $subject } : { $reason }
build-violation-patch-cards-exceed-memory = Mémoire totale des Patch Cards : { $used } Mo ; la limite est de { $limit } Mo.
build-violation-patch-card4-wrong-slot-reason = Installée dans l’emplacement Mod Card { $actual_slot } ; appartient à { $expected_slot }.
build-violation-patch-card4-not-in-catalog-reason = L’emplacement Mod Card { $actual_slot } ne figure pas au catalogue de ce jeu.
build-violation-folder-not-full = { $required ->
    [one] Le Folder contient { $used } de l’unique puce requise.
   *[other] Le Folder contient { $used } des { $required } puces requises.
}
build-violation-chip-illegal-for-game = Absente de cette édition du jeu.
build-violation-chip-other-version = Provient de { $other } ; non autorisée dans { $version }.
build-violation-chip-code-unavailable = Ce code n’est pas disponible pour cette puce.
build-violation-too-many-copies-of-chip = { $used ->
    [one] 1 exemplaire est installé ; la limite est de { $limit }.
   *[other] { $used } exemplaires sont installés ; la limite est de { $limit }.
}
build-violation-too-many-navi-chips = { $used ->
    [one] Le Folder contient 1 puce Navi ; la limite est de { $limit }.
   *[other] Le Folder contient { $used } puces Navi ; la limite est de { $limit }.
}
build-violation-too-many-mega-chips = { $used ->
    [one] Le Folder contient 1 puce Mega ; la limite est de { $limit }.
   *[other] Le Folder contient { $used } puces Mega ; la limite est de { $limit }.
}
build-violation-too-many-giga-chips = { $used ->
    [one] Le Folder contient 1 puce Giga ; la limite est de { $limit }.
   *[other] Le Folder contient { $used } puces Giga ; la limite est de { $limit }.
}
build-violation-too-many-dark-chips = { $used ->
    [one] Le Folder contient 1 puce Dark ; la limite est de { $limit }.
   *[other] Le Folder contient { $used } puces Dark ; la limite est de { $limit }.
}
build-violation-regular-chip-exceeds-memory = La puce Reg utilise { $used }MB ; la limite est de { $limit }MB.
build-violation-tag-chips-exceed-memory = Les puces Tag utilisent { $used }MB ; la limite est de { $limit }MB.
build-violation-navicust-invalid-shape-reason = Placée sur la grille avec une forme invalide.
save-edit-sort = Trier
save-edit-clear = Tout effacer
folder-sort-id = ID
folder-sort-name = Nom
folder-sort-code = Code
folder-sort-attack = Attaque
folder-sort-ap = AP
folder-sort-element = Élément
folder-sort-mb = MB
folder-sort-hp = HP
folder-sort-sp = SP
navi-base-hp = HP
navi-buster-attack = Attaque
navi-buster-rapid = Cadence
navi-buster-charge = Charge
navicust-edit-grid = NaviCust
navicust-edit-rotate = Pivoter
navicust-edit-compress = Compresser
navicust-edit-uncompress = Décompresser
navicust-board = Plateau
navicust-command-line = Ligne de commande
navicust-plus-part = Pièce plus
navicust-out-of-bounds = Hors limites
navicust-color = Couleur
navicust-size = Taille
navicust-in-hand = En main
navicust-put-away = Ranger
navicust-click-to-put-away = Cliquer pour ranger
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = Nom
patch-card-sort-mb = MB
patch-card4-none = Aucune
mod-card-max-hp = HP max. +{ $amount }
mod-card-buster-attack = Attaque du Buster { $level }
mod-card-b-button = Bouton B : { $shot }
mod-card-b-charge = B chargé : { $shot }
mod-card-b-left = B + ← : { $shot }
mod-card-custom = Custom +{ $amount }
mod-card-mega-folder = Mega chips +{ $amount }
mod-card-giga-folder = Giga chips +{ $amount }
mod-card-triple-supporter = Triple Supporter
mod-card-full-synchro = Full Synchro
mod-card-all-guard = All Guard
mod-card-panel-step = { $panel ->
    [broken] Pas : panneau brisé
    [cracked] Pas : panneau fissuré
    [metal] Pas : panneau en métal
   *[holy] Pas : panneau sacré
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
    [red] MegaMan rouge
    [yellow] MegaMan jaune
    [white] MegaMan blanc
   *[green] MegaMan vert
}
mod-card-pet-menu = { $color ->
    [blue] Menu du PET : bleu
    [pink] Menu du PET : rose
    [green] Menu du PET : vert
   *[black] Menu du PET : noir
}
mod-card-shot = { $shot ->
    [zap-ring] Zap Ring
    [water-gun] Pistolet à eau
    [flower] Fleur
    [reflect] Réflexion
    [guts-machine-gun] Guts Machine Gun
    [trap] Puce piège au hasard
    [cracked-panel] Panneau fissuré
    [poison-panel] Panneau empoisonné
    [grass-panel] Panneau d’herbe
   *[ice-panel] Panneau de glace
}
mod-card-bug = { $bug ->
    [confused] Commence le combat confus
    [auto-move] Avance tout seul
    [hp] Bug de HP
    [custom-hp] Bug de HP en Custom
    [custom-less] Custom −1
   *[poison-step] Pas : panneau empoisonné
}
auto-battle-data-secondary-standard-chips = Standard chips (secondaire)
auto-battle-data-standard-chips = Standard chips
auto-battle-data-mega-chips = Mega chips
auto-battle-data-giga-chip = Giga chip
auto-battle-data-combos = Combos
auto-battle-data-program-advance = Program advance
auto-battle-data-edit-used = Usages
auto-battle-data-edit-secondary = Sec.
save-tab-program-deck = Program Deck
save-tab-party = Équipe
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = Slot-in { $max }MB
party-partners = Partenaires
party-in-party = Déjà dans l'équipe
party-free = Libres
party-needs-slots = { $count ->
    [one] Nécessite { $count } emplacement
   *[other] Nécessite { $count } emplacements
}
bn5ds-leader = Chef
bn5ds-team-none = (aucun)
bn5ds-chip-attack = Chip
bn5ds-partycust-empty = Aucun programme
build-violation-partycust-gauge = { $used ->
    [one] La jauge du personnalisateur utilise 1 bloc ; la limite est de { $limit }.
   *[other] La jauge du personnalisateur utilise { $used } blocs ; la limite est de { $limit }.
}
build-violation-partycust-gauge-with-program = { $cost ->
    [one] Ce programme utilise 1 bloc ; le total est de { $used } ; la limite est de { $limit }.
   *[other] Ce programme utilise { $cost } blocs ; le total est de { $used } ; la limite est de { $limit }.
}
build-violation-partycust-copies = { $used ->
    [one] 1 exemplaire équipé ; la limite est de { $limit }.
   *[other] { $used } exemplaires équipés ; la limite est de { $limit }.
}
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = Choisir un jeu
play-saves-count = { $count ->
    [one] { $count } sauvegarde
   *[other] { $count } sauvegardes
}
play-no-rom = ROM introuvable
play-patch = Patch
play-version = Version
play-solo = Jouer en solo
save-error-empty = Saisissez un nom.
save-error-invalid = Ce nom ne peut pas être utilisé.
save-error-exists = Une sauvegarde porte déjà ce nom.
save-error-failed = Échec : { $error }
hint-move = Déplacer
hint-choose = Choisir
hint-back = Retour
hint-close = Fermer
hint-cancel = Annuler
hint-game = Choisir un jeu
hint-tab = Changer d'onglet
hint-copy = Copier
session-resume = Reprendre
session-quit = Quitter le jeu
session-failed = Le jeu n'a pas pu démarrer
session-failed-close = OK
hint-menu = Menu
replay-seek = Avancer/reculer
replay-controls = Commandes
replay-key-space = Espace
replay-stop = Arrêter la lecture
replay-missing-rom = Un jeu nécessaire manque à ta bibliothèque.
hint-setting = Changer un réglage
lobby-is-ready = Prêt
lobby-not-ready = Pas prêt
lobby-code-label = Code de liaison
lobby-send-code = Envoie-le à ton adversaire.
lobby-copy = Copier
lobby-copied = Copié
lobby-match = Match
lobby-link = Liaison
lobby-not-connected = Non connecté
lobby-on = Oui
lobby-off = Non
hint-drop = Lâcher
hint-place = Placer
hint-replace = Remplacer
hint-regular = Régulier
hint-tag = Tag
hint-reorder = Déplacer
hint-remove = Retirer
hint-pick-up = Prendre
hint-put-in = Mettre
hint-take = Prendre
hint-add = Ajouter
edit-navi = Navi
edit-search = Rechercher…
edit-card-installed = Installée
edit-card-needs = Nécessite { $mb }MB
edit-library = Bibliothèque
edit-cards = Cartes
edit-not-legal = Cette configuration enfreint les règles du jeu.
edit-other-versions = Afficher les puces des autres versions
edit-cant-save = Enregistrement impossible : { $problem }
edit-save-anyway-title = Cette configuration enfreint les règles du jeu. L’enregistrer quand même ?
edit-save-anyway-body = En match, votre adversaire est averti que votre configuration n’est pas valide et peut voir pourquoi.
edit-save-anyway = Enregistrer quand même
edit-no-regular = Ce jeu n'a pas de puce régulière.
edit-no-tag = Ce jeu n'a pas de puces Tag.
edit-tag-not-regular = Une puce Tag ne peut pas être la puce régulière.
edit-regular-not-tag = La puce régulière ne peut pas être une puce Tag.
edit-navicust-full = Le NaviCust est plein.
edit-folder-full = Le dossier est plein.
edit-add-chips = Ajouter des puces
edit-no-chips-found = Aucune puce trouvée.
edit-no-cards-found = Aucune carte trouvée.
edit-no-programs-found = Aucun programme trouvé.
edit-all = Toutes
edit-part-doesnt-fit = Ça ne rentre pas là.
edit-not-saved = La sauvegarde n'a pas été écrite : { $error }
edit-discard-title = Abandonner les modifications ?
edit-discard = Abandonner
edit-keep-editing = Continuer
hint-switch = Activer/désactiver
hint-count = Compter
hint-type-count = Saisir un nombre
hint-zero = Zéro
edit-slot = Emplacement
edit-effects = Effets
edit-bugs = Bugs
edit-slots = Emplacements
edit-empty = Vide
edit-up = Monter
edit-down = Descendre
edit-cost = Coût
edit-programs = Programmes
edit-solid-parts = Pièces pleines
edit-plus-parts = Pièces plus
edit-file = Fichier
edit-armor = Armure
edit-style = Style
edit-style-off-color = Trop de pièces d'une autre couleur
edit-ex-code = Code EX
edit-ex-code-none = Aucun
edit-part-copies = Ses autres copies ne rentreraient pas, compressées de la même façon.
navicust-bug = { $bug ->
    [movement] Bug de déplacement
    [hp] Bug de HP
    [custom-hp] Bug de HP en Custom
    [panel] Bug de panneaux
    [buster] Bug du Buster
    [shot] Bug du tir B
    [gauge] Jauge Custom lente
    [encounters] Plus de rencontres
    [support] Pas de Navi de soutien
    [result] Zennys seulement
    [auto-chips] Chips utilisées automatiquement
    [poison-step] Pas : panneaux empoisonnés
    [half-hp] HP réduits de moitié
   *[custom] Custom −{ $amount }
}
replays-chart-none = Aucun graphique de PV pour ce replay.
link-connection = Connexion
link-jitter = Gigue
link-seat = Place
link-round-trip = Aller-retour
link-rollback = Retour arrière
link-speed = Vitesse
