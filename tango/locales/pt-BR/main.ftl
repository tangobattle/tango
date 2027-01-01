# Everything Tango says, in this language.

# Endonym for this locale; shown in the language picker.
LANGUAGE = Português (Brasil)
window-title = Tango
    .running = Tango (em execução)
# Tooltip on the top bar's close button (fullscreen only).
window-quit = Sair do Tango
crash =
    Oops, Tango encontrou um erro e parou de funcionar!

    Ao relatar este erro, por favor, inclua o seguinte arquivo de log:

    { $path }
crash-no-log =
    Oops, Tango encontrou um erro e parou de funcionar!

    { $error }
discord-presence-looking = Procurando Partida
discord-presence-in-single-player = No singleplayer
discord-presence-in-lobby = Na sala de espera
discord-presence-in-progress = Partida em progresso
# === translations ===
tab-play = Jogar
tab-replays = Replays
tab-patches = Patches
tab-settings = Ajustes
play-no-game = Nenhum jogo selecionado
save-actions = Ações do save
save-open-folder = Abrir pasta
save-duplicate = Duplicar
save-rename = Renomear
save-delete = Excluir
save-rename-confirm = Renomear
save-delete-confirm = Excluir
save-action-cancel = Cancelar
save-delete-prompt = Excluir { $name }?
save-name-placeholder = Novo nome
save-new = Novo save
save-new-confirm = Criar
save-template-default = (padrão)
empty-scanning-title = Analisando sua biblioteca…
empty-scanning-body = Lendo ROMs, saves e patches.
empty-no-roms-title = Nenhuma ROM encontrada
empty-no-roms-body = Coloque seus arquivos .gba de Battle Network / Rockman EXE em:
empty-no-saves-title = Sem saves para este jogo
empty-no-saves-body = Coloque um .sav para este jogo em:
empty-no-saves-body-web = Adicione um .sav para este jogo.
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = falhou
play-no-patch = Nenhum patch selecionado
play-version-placeholder = —
play-link-code = Código de conexão (deixe vazio para gerar um aleatório)
play-training = Treino
training-opponent-view = Visualização do oponente
opponent-view-off = Desativado
opponent-view-picture-in-picture = Imagem em imagem
opponent-view-stack-horizontally = Empilhar horizontalmente
opponent-view-stack-vertically = Empilhar verticalmente
training-swap = Trocar de lado
play-fight = Batalhar!
play-cancel = Cancelar
play-status-connecting = Conectando ao servidor de matchmaking…
play-status-direct-connecting = Conectando ao oponente…
play-status-waiting-opponent = Aguardando oponente…
play-status-negotiating = Negociando…
play-status-failed = Falha na conexão
play-status-signaling-version-too-old = Esta versão do Tango é muito antiga para jogar online. Atualize o Tango.
play-status-signaling-version-too-new = O servidor de matchmaking está desatualizado para esta versão do Tango.
play-status-signaling-rejected = O servidor de matchmaking recusou a conexão: { $reason }
play-status-signaling-unreachable = Não foi possível acessar o servidor de matchmaking: { $error }
play-status-signaling-failed = Falha no matchmaking: { $error }
play-status-peer-connection-failed = Não foi possível conectar ao outro jogador: { $error }
play-status-negotiate-expected-hello = O outro jogador não enviou o handshake esperado.
play-status-negotiate-version-too-old = O outro jogador está usando uma versão mais antiga do Tango.
play-status-negotiate-version-too-new = O outro jogador está usando uma versão mais nova do Tango.
play-status-negotiate-failed = Ocorreu um erro durante a negociação: { $error }
lobby-waiting = Aguardando…
lobby-no-game = (nenhum jogo selecionado)
lobby-latency = Ping: { $ms } ms
lobby-latency-direct = Ping (direto): { $ms } ms
lobby-latency-relayed = Ping (retransmitido): { $ms } ms
lobby-direct-host = Hospedando na porta UDP: { $port }
lobby-direct-connect = Conectando via UDP: { $target }
lobby-handshake = Trocando ajustes…
lobby-match-type = Tipo de partida
lobby-frame-delay-suggest = Sugerir com base no ping
lobby-no-match-types = (sem tipos de partida para este jogo)
lobby-pick-game-first = Escolha um jogo primeiro
lobby-compat-ok = Compatível — pronto para jogar.
lobby-compat-missing-game = Um lado não escolheu jogo.
lobby-compat-missing-rom = Jogo ou patch não está instalado em ambos os lados.
lobby-compat-fetching-patch = Baixando o patch para esta partida…
lobby-compat-fetching-patch-progress = Baixando o patch para esta partida… { $percent }%
lobby-compat-patch-failed = Não foi possível baixar o patch para esta partida
lobby-compat-version-mismatch = Versões do jogo não batem (patch / ROM diferente).
lobby-compat-sim-too-old = O netplay deste jogo mudou desde a versão do Tango do seu oponente — ele precisa atualizar.
lobby-compat-sim-too-new = O netplay deste jogo mudou desde a sua versão do Tango — você precisa atualizar.
lobby-compat-match-mismatch = Tipo de partida não bate.
lobby-game-mismatch = Os jogos não batem
lobby-game-mismatch-theirs = Seu oponente está usando { $game }.
lobby-ready = Pronto
lobby-unready = Não pronto
lobby-match-starting = Iniciando…
lobby-blind-mine = Ocultar configuração
lobby-blind-peer-on = O oponente está ocultando a configuração dele.
lobby-blind-self-on = Você está ocultando sua configuração.
session-opponent = Configuração do oponente
session-self = Minha configuração
session-dock-self = Fixar minha configuração
session-dock-opponent = Fixar configuração do oponente
session-build-warning-title = O oponente tem uma configuração inválida
session-build-warning-show-violations = Ver violações
session-build-warning-hide-violations = Ocultar violações
session-stat-skew = Desvio
# Reconnect / data folder / save-view tabs
session-stat-lead = Vantagem
session-results-victory = Vitória!
session-results-defeat = Derrota
session-results-draw = Empate
session-results-no-contest = Partida encerrada
session-results-disconnected = O oponente desconectou
session-results-no-rounds = A partida terminou antes de um round ser decidido.
session-results-vs = vs { $nickname }
session-results-you = Você
session-results-round = Round { $number }
session-results-draws = { $count ->
    [one] 1 round terminou empatado
   *[other] { $count } rounds terminaram empatados
}
session-results-watch-replay = Assistir replay
session-results-done = Concluído
save-copy = Copiar
copied = Copiado!
# Patch card editor
save-empty = Este save não tem dados para esta visualização.
replays-filter-all-games = Todos os jogos
replays-filter-any-time = Qualquer data
replays-filter-past-day = Últimas 24 horas
replays-filter-past-week = Última semana
replays-filter-past-month = Último mês
replays-filter-past-year = Último ano
replays-filter-search-placeholder = Pesquisar replays…
replays-analyzing = Analisando replay…
replays-show-incomplete = Mostrar incompletos
replays-direct-marker = (direto)
replays-watch = Assistir
replays-export = Exportar
replays-export-progress = Renderizando…
replays-export-cancel = Cancelar
replays-export-cancelling = Cancelando…
replays-export-success = Renderização concluída.
replays-export-error = Falha na renderização: { $error }
replays-export-no-ffmpeg = é necessário o ffmpeg. Instale-o e tente novamente.
replays-export-no-rounds = nenhum round selecionado para exportar
replays-export-open = Abrir
replays-export-scale = Escala
replays-export-scale-raw = bruto
replays-export-twosided = Dois lados
replays-export-rounds = Rounds:
replays-export-setup = Preparação
replays-export-rounds-analyzing = Rounds: analisando a partida…
replays-export-save-as = Salvar como…
playback-close = Fechar
playback-play = Reproduzir
playback-pause = Pausar
playback-next-frame = Próximo quadro
playback-speed = Velocidade
playback-speed-custom-screen = 2× durante qualquer tela Custom
playback-input-display = Exibir entradas (I)
playback-clip-start = Marcar início do clipe
playback-clip-end = Marcar fim do clipe
playback-clip-clear = Limpar marcas do clipe
playback-clip-export = Exportar clipe
playback-disconnect = Desconectar
playback-disconnect-prompt = Desconectar desta partida?
playback-disconnect-detail = Você encerrará a partida com o oponente.
playback-cancel = Cancelar
playback-reconnecting = Conexão perdida
playback-reconnecting-detail = Reconectando…
playback-priming-match = Iniciando a partida…
playback-priming-match-detail = Os dois jogos estão iniciando até a batalha.
playback-priming-peer = Aguardando o oponente…
playback-priming-peer-detail = O jogo dele ainda está iniciando.
playback-priming-replay = Iniciando o replay…
playback-priming-replay-detail = Os jogos estão iniciando até a batalha.
playback-priming-elapsed = { $secs } s
replays-select-prompt = Selecione um replay.
replays-streamer-hidden = Histórico de HP e chips oculto no modo streamer.
replays-streamer-show = Mostrar
replays-queue-add = Adicionar à fila
replays-queue-count = { $n } na fila
replays-queue-play = Reproduzir fila
replays-queue-clear = Limpar fila
replays-queue-missing = Arquivo de replay não encontrado
replays-queue-up-next = { $n } a seguir
playback-queue-autoplay = Reproduzir automaticamente o próximo da fila
replays-scanning = Analisando replays…
play-opponent = Oponente
replays-round-count = { $count ->
    [one] 1 round
   *[other] { $count } rounds
}
replays-incomplete = incompleto
play-you = Você
patches-refresh = Atualizar
patches-refreshing = Atualizando…
patches-refresh-failed = Falha ao atualizar: { $error }
patches-install = Instalar
patches-uninstall = Remover
patches-installed = Instalado
patches-cancel = Cancelar download
replays-patch-downloading = Baixando o patch deste replay…
replays-patch-downloading-progress = Baixando o patch deste replay… { $percent }%
replays-patch-download-failed = Não foi possível baixar o patch deste replay
replays-watch-in-lobby = Saia do lobby para assistir a um replay.
patches-downloading = Baixando…
patches-downloading-progress = Baixando… { $percent }%
patches-download-failed = Falha no download
patches-retry = Tentar novamente
patches-reveal-package = Mostrar pacote
patches-open-folder = Abrir pasta
patches-favorite = Favorito
patches-unfavorite = Remover dos favoritos
patches-search-placeholder = Buscar patches…
patches-filter-all = Todos
patches-filter-installed = Instalados
patches-filter-available = Disponíveis
patches-select-prompt = Selecione um patch.
patches-scanning = Analisando patches…
patches-readme-placeholder = Este patch não tem README.
patches-details-authors = Autores:
patches-details-license = Licença:
    .all-rights-reserved = Todos os direitos reservados
patches-details-source = Website:
patches-details-games = Jogos compatíveis:
patches-netplay-compatibility = Compatibilidade de netplay:
patches-netplay-isolated = Somente esta versão
patches-netplay-vanilla = Joga com o jogo sem patch
patches-netplay-group = Joga com: { $group }
settings-section-general = Geral
settings-section-graphics = Gráficos
settings-section-netplay = Netplay
settings-section-audio = Áudio
settings-volume = Volume
settings-nickname = Apelido
settings-language = Idioma
settings-streamer-mode = Modo streamer
settings-section-about = Sobre
settings-about-made-with = Feito com
settings-about-show = Créditos e licenças
about-credits = Créditos
about-credits-note = Quem fez o Tango
about-font = Fonte
about-no-license = Nenhuma licença informada
about-no-license-file = O pacote não inclui um arquivo de licença. A licença é a indicada acima.
settings-section-input = Controles
settings-input-press-key = Pressione uma tecla
settings-input-press-button = Pressione um botão
settings-input-add-key = Adicionar uma tecla
settings-input-add-button = Adicionar um botão
settings-input-remove = Remover { $input }
settings-input-reset = Restaurar controles
settings-input-keyboard = Teclado
settings-input-controller = Controle
input-key-move = Mover
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = Start
input-key-select = Select
input-key-mic = Soprar no microfone
input-key-speed-up = Avanço rápido
input-key-setups = Mostrar configurações
input-gamepad-south = Botão de baixo
input-gamepad-east = Botão da direita
input-gamepad-west = Botão da esquerda
input-gamepad-north = Botão de cima
input-gamepad-dpad = Direcional { $arrow }
input-gamepad-left-stick = Analógico E { $arrow }
input-gamepad-right-stick = Analógico D { $arrow }
input-gamepad-touchpad = Touchpad
settings-theme = Tema
settings-theme-dark = Escuro
settings-theme-light = Claro
settings-accent = Cor de destaque
settings-accent-tango-green = Verde Tango
settings-accent-megaman-blue = Azul MegaMan
settings-accent-protoman-red = Vermelho ProtoMan
settings-accent-roll-pink = Rosa Roll
settings-accent-gutsman-yellow = Amarelo GutsMan
settings-accent-bass-purple = Roxo Bass
settings-group-patches = Patches
settings-matchmaking-endpoint = Endpoint do matchmaking
settings-data-folder = Pasta de dados
settings-data-folder-change = Mudar…
settings-files = Arquivos
files-add = Adicionar arquivos…
files-download = Baixar
files-added = Adicionados. ROMs: { $roms } · Saves: { $saves } · Replays: { $replays }
files-unknown = Não é uma ROM, um save nem um replay: { $count }
welcome-step-roms-description-web = Escolha suas ROMs de Battle Network / Rockman EXE (.gba, .nds). Este navegador as guarda.
welcome-step-roms-description-mobile = Escolha suas ROMs de Battle Network / Rockman EXE (.gba, .nds). O Tango guarda uma cópia de cada uma.
settings-patch-repo = Repositório de patches
settings-enable-patch-autoupdate = Ativar atualização automática
settings-allow-prerelease-upgrades = Incluir prereleases ao buscar atualizações
settings-netplay-frame-delay = Atraso de quadros
settings-use-relay = Usar servidor relay
settings-use-relay-auto = Automático
settings-use-relay-always = Sempre
settings-use-relay-never = Nunca
settings-window-size = Tamanho da janela
settings-fullscreen = Tela cheia
settings-video-filter = Filtro de vídeo
    .null = Nenhum
    .hq2x = hq2x
    .hq3x = hq3x
    .hq4x = hq4x
    .mmpx = MMPX
settings-ui-scale = Escala da interface
settings-fractional-scaling = Escala fracionária
settings-ds-screen-stacking = Disposição
settings-ds-screen-stacking-horizontal = Horizontal
settings-ds-screen-stacking-vertical = Vertical
settings-ds-screen-stacking-primary-only = Somente tela principal
settings-ds-primary-screen = Tela principal
settings-ds-primary-screen-upper = Tela superior
settings-ds-primary-screen-touch = Tela de toque
settings-hide-emulator-border = Ocultar borda do emulador
updater-latest-version = Última versão: { $version }
updater-checking = Verificando atualizações…
updater-available = O Tango v{ $version } está disponível.
updater-update-now = Atualizar agora
updater-not-now = Agora não
updater-up-to-date = v{ $version } (atualizado)
updater-updating = Atualizando para o Tango v{ $version }…
updater-failed = Não foi possível atualizar para o Tango v{ $version }.
welcome-title = Bem-vindo ao Tango!
welcome-subtitle = Faltam só alguns passos antes de começar a jogar.
welcome-continue = Terminei!
welcome-step-roms = Adicione suas ROMs
welcome-step-roms-description = Coloque seus arquivos .gba de Battle Network / Rockman EXE em:
welcome-step-roms-detected = { $count } ROMs detectadas.
welcome-step-nickname = Defina seu apelido
welcome-step-nickname-description = Você pode alterá-lo a qualquer momento em Ajustes.
# Auto Battle Data editor
welcome-open-folder = Abrir pasta
welcome-roms-needed = Adicione pelo menos uma ROM para continuar.
rescan = Recarregar
save-review = Revisar
save-tab-navicust = NaviCust
save-tab-folder = Folder
save-tab-patch-cards = Patch Cards
save-tab-auto-battle-data = Auto Battle Data
save-file = Arquivo { $num }
folder-group = Agrupar por chip
folder-group-short = Agrupar
save-copy-image = Copiar como imagem
save-edit = Editar
save-edit-save = Salvar
save-edit-cancel = Cancelar
folder-edit-folder = Folder
folder-class-standard = Padrão
folder-count-chips = Chips
folder-count-navi = Navi
folder-count-mega = Mega
folder-count-giga = Giga
folder-count-dark = Dark
folder-count-regular = Reg
folder-count-tag = Tag
folder-count-run = MB
folder-count-slot-in = Slot-in
build-chip-unknown = Chip nº { $id }
build-patch-card-unknown = Carta de patch nº { $id }
build-navicust-part-unknown = Peça do NaviCust nº { $id }
build-violation-navicust-materialization = A grade materializada do NaviCust não corresponde às peças instaladas.
build-violation-chip-illegal-for-program-deck = Não é um chip de programa válido para este slot.
build-violation-program-deck-exceeds-memory = O deck conectado usa { $used }MB; sua capacidade é { $limit }MB.
build-violation-slot-in-chip-exceeds-memory = Este chip SLOT IN usa { $used }MB; o limite é { $limit }MB.
build-violation-program-deck-missing-navi = O deck de programa não tem um chip Navi válido.
build-violation = { $subject }: { $reason }
build-violation-patch-cards-exceed-memory = Memória total dos Patch Cards: { $used }MB; o limite é { $limit }MB.
build-violation-patch-card4-wrong-slot-reason = Instalada no slot de Mod Card { $actual_slot }; pertence ao { $expected_slot }.
build-violation-patch-card4-not-in-catalog-reason = O slot de Mod Card { $actual_slot } não está no catálogo deste jogo.
build-violation-folder-not-full = { $required ->
    [one] O Folder contém { $used } do único chip necessário.
   *[other] O Folder contém { $used } dos { $required } chips necessários.
}
build-violation-chip-illegal-for-game = Não está nesta edição do jogo.
build-violation-chip-other-version = De { $other }; não é permitido em { $version }.
build-violation-chip-code-unavailable = Este código não está disponível para este chip.
build-violation-too-many-copies-of-chip = { $used ->
    [one] Há 1 cópia instalada; o limite é { $limit }.
   *[other] Há { $used } cópias instaladas; o limite é { $limit }.
}
build-violation-too-many-navi-chips = { $used ->
    [one] O Folder contém 1 chip Navi; o limite é { $limit }.
   *[other] O Folder contém { $used } chips Navi; o limite é { $limit }.
}
build-violation-too-many-mega-chips = { $used ->
    [one] O Folder contém 1 chip Mega; o limite é { $limit }.
   *[other] O Folder contém { $used } chips Mega; o limite é { $limit }.
}
build-violation-too-many-giga-chips = { $used ->
    [one] O Folder contém 1 chip Giga; o limite é { $limit }.
   *[other] O Folder contém { $used } chips Giga; o limite é { $limit }.
}
build-violation-too-many-dark-chips = { $used ->
    [one] O Folder contém 1 chip Dark; o limite é { $limit }.
   *[other] O Folder contém { $used } chips Dark; o limite é { $limit }.
}
build-violation-regular-chip-exceeds-memory = O chip Reg usa { $used }MB; o limite é { $limit }MB.
build-violation-tag-chips-exceed-memory = Os chips Tag usam { $used }MB; o limite é { $limit }MB.
build-violation-navicust-invalid-shape-reason = Colocada na grade com uma forma inválida.
save-edit-sort = Ordenar
save-edit-clear = Limpar tudo
folder-sort-id = ID
folder-sort-name = Nome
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
navicust-edit-rotate = Girar
navicust-edit-compress = Comprimir
navicust-edit-uncompress = Descomprimir
navicust-board = Tabuleiro
navicust-command-line = Linha de comando
navicust-plus-part = Peça plus
navicust-out-of-bounds = Fora dos limites
navicust-color = Cor
navicust-size = Tamanho
navicust-in-hand = Na mão
navicust-put-away = Guardar
navicust-click-to-put-away = Clique para guardar
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = Nome
patch-card-sort-mb = MB
patch-card4-none = Nenhuma
mod-card-max-hp = HP máx. +{ $amount }
mod-card-buster-attack = Ataque do Buster { $level }
mod-card-b-button = Botão B: { $shot }
mod-card-b-charge = B carregado: { $shot }
mod-card-b-left = B + ←: { $shot }
mod-card-custom = Custom +{ $amount }
mod-card-mega-folder = Mega chips +{ $amount }
mod-card-giga-folder = Giga chips +{ $amount }
mod-card-triple-supporter = Triple Supporter
mod-card-full-synchro = Full Synchro
mod-card-all-guard = All Guard
mod-card-panel-step = { $panel ->
    [broken] Passo: painel quebrado
    [cracked] Passo: painel rachado
    [metal] Passo: painel de metal
   *[holy] Passo: painel sagrado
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
    [red] MegaMan vermelho
    [yellow] MegaMan amarelo
    [white] MegaMan branco
   *[green] MegaMan verde
}
mod-card-pet-menu = { $color ->
    [blue] Menu do PET: azul
    [pink] Menu do PET: rosa
    [green] Menu do PET: verde
   *[black] Menu do PET: preto
}
mod-card-shot = { $shot ->
    [zap-ring] Zap Ring
    [water-gun] Pistola d’água
    [flower] Flor
    [reflect] Reflexo
    [guts-machine-gun] Guts Machine Gun
    [trap] Chip de armadilha aleatório
    [cracked-panel] Painel rachado
    [poison-panel] Painel venenoso
    [grass-panel] Painel de grama
   *[ice-panel] Painel de gelo
}
mod-card-bug = { $bug ->
    [confused] Começa a batalha confuso
    [auto-move] Avança sozinho
    [hp] Bug de HP
    [custom-hp] Bug de HP no Custom
    [custom-less] Custom −1
   *[poison-step] Passo: painel venenoso
}
auto-battle-data-secondary-standard-chips = Standard chips (secundários)
auto-battle-data-standard-chips = Standard chips
auto-battle-data-mega-chips = Mega chips
auto-battle-data-giga-chip = Giga chip
auto-battle-data-combos = Combos
auto-battle-data-program-advance = Program advance
auto-battle-data-edit-used = Usos
auto-battle-data-edit-secondary = Sec.
save-tab-program-deck = Program Deck
save-tab-party = Equipe
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = Slot-in { $max }MB
party-partners = Parceiros
party-in-party = Já na equipe
party-free = Livres
party-needs-slots = { $count ->
    [one] Precisa de { $count } espaço
   *[other] Precisa de { $count } espaços
}
bn5ds-leader = Líder
bn5ds-team-none = (nenhum)
bn5ds-chip-attack = Chip
bn5ds-partycust-empty = Sem programas
build-violation-partycust-gauge = { $used ->
    [one] O medidor do Customizador usa 1 bloco; o limite é { $limit }.
   *[other] O medidor do Customizador usa { $used } blocos; o limite é { $limit }.
}
build-violation-partycust-gauge-with-program = { $cost ->
    [one] Este programa usa 1 bloco; o total é { $used }; o limite é { $limit }.
   *[other] Este programa usa { $cost } blocos; o total é { $used }; o limite é { $limit }.
}
build-violation-partycust-copies = { $used ->
    [one] 1 cópia equipada; o limite é { $limit }.
   *[other] { $used } cópias equipadas; o limite é { $limit }.
}
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = Escolher um jogo
play-saves-count = { $count ->
    [one] { $count } save
   *[other] { $count } saves
}
play-no-rom = ROM não encontrada
play-patch = Patch
play-version = Versão
play-solo = Jogar sozinho
save-error-empty = Digite um nome.
save-error-invalid = Esse nome não pode ser usado.
save-error-exists = Já existe um save com esse nome.
save-error-failed = Não deu certo: { $error }
hint-move = Mover
hint-choose = Escolher
hint-back = Voltar
hint-close = Fechar
hint-cancel = Cancelar
hint-game = Escolher um jogo
hint-tab = Trocar de aba
hint-copy = Copiar
session-resume = Continuar
session-quit = Sair do jogo
session-failed = Não foi possível iniciar o jogo
session-failed-close = OK
hint-menu = Menu
replay-seek = Pular
replay-controls = Controles
replay-key-space = Espaço
replay-stop = Parar de assistir
replay-missing-rom = Falta na sua biblioteca um jogo necessário.
hint-setting = Mudar uma configuração
lobby-is-ready = Pronto
lobby-not-ready = Não pronto
lobby-code-label = Código de link
lobby-send-code = Envie para o seu oponente.
lobby-copy = Copiar
lobby-copied = Copiado
lobby-match = Partida
lobby-link = Conexão
lobby-not-connected = Sem conexão
lobby-on = Ligado
lobby-off = Desligado
hint-drop = Soltar
hint-place = Colocar
hint-replace = Substituir
hint-regular = Regular
hint-tag = Tag
hint-reorder = Mover
hint-remove = Remover
hint-pick-up = Pegar
hint-put-in = Colocar
hint-take = Pegar
hint-add = Adicionar
edit-navi = Navi
edit-search = Buscar…
edit-card-installed = Instalado
edit-card-needs = Precisa de { $mb }MB
edit-library = Biblioteca
edit-cards = Cartões
edit-not-legal = Esta build quebra as regras do jogo.
edit-other-versions = Mostrar chips de outras versões
edit-cant-save = Não é possível salvar: { $problem }
edit-save-anyway-title = Esta build quebra as regras do jogo. Salvar mesmo assim?
edit-save-anyway-body = Em uma partida, seu oponente é avisado de que sua configuração é inválida e pode ver o motivo.
edit-save-anyway = Salvar mesmo assim
edit-no-regular = Este jogo não tem chip Regular.
edit-no-tag = Este jogo não tem chips Tag.
edit-tag-not-regular = Um chip Tag não pode ser o chip Regular.
edit-regular-not-tag = O chip Regular não pode ser um chip Tag.
edit-navicust-full = O NaviCust está cheio.
edit-folder-full = A pasta está cheia.
edit-add-chips = Adicionar chips
edit-no-chips-found = Nenhum chip encontrado.
edit-no-cards-found = Nenhum cartão encontrado.
edit-no-programs-found = Nenhum programa encontrado.
edit-all = Todos
edit-part-doesnt-fit = Não cabe aí.
edit-not-saved = O save não foi gravado: { $error }
edit-discard-title = Descartar as alterações?
edit-discard = Descartar
edit-keep-editing = Continuar editando
hint-switch = Ligar/desligar
hint-count = Contar
hint-type-count = Digitar quantidade
hint-zero = Zerar
edit-slot = Espaço
edit-effects = Efeitos
edit-bugs = Bugs
edit-slots = Espaços
edit-empty = Vazio
edit-up = Subir
edit-down = Descer
edit-cost = Custo
edit-programs = Programas
edit-solid-parts = Peças sólidas
edit-plus-parts = Peças plus
edit-file = Arquivo
edit-armor = Armadura
edit-style = Estilo
edit-style-off-color = Peças demais de outra cor
edit-ex-code = Código EX
edit-ex-code-none = Nenhum
edit-part-copies = As outras cópias não caberiam comprimidas do mesmo jeito.
navicust-bug = { $bug ->
    [movement] Bug de movimento
    [hp] Bug de HP
    [custom-hp] Bug de HP no Custom
    [panel] Bug de painéis
    [buster] Bug do Buster
    [shot] Bug do tiro com B
    [gauge] Barra Custom lenta
    [encounters] Mais encontros
    [support] Sem Navi de apoio
    [result] Só Zennys
    [auto-chips] Chips usados sozinhos
    [poison-step] Deixa painéis venenosos ao pisar
    [half-hp] HP pela metade
   *[custom] Custom −{ $amount }
}
replays-chart-none = Não há gráfico de HP para este replay.
link-connection = Conexão
link-jitter = Variação
link-seat = Posição
link-round-trip = Ida e volta
link-rollback = Retrocesso
link-speed = Velocidade
