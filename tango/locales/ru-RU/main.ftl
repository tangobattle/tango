# Everything Tango says, in this language.

# Endonym for this locale; shown in the language picker.
LANGUAGE = Русский
window-title = Танго
    .running = Танго(запушен)
# Tooltip on the top bar's close button (fullscreen only).
window-quit = Выйти из Танго
crash =
    Ой, Танго столкнулся с ошибкой и Сломался!

    При сообщении о Поломке, пожалуйста, укажите следующий файл журнала:

    { $path }
crash-no-log =
    Упс, Танго столкнулся с ошибкой и Сломался!

    { $error }
discord-presence-looking = Поиск матча
discord-presence-in-single-player = В одиночной игре
discord-presence-in-lobby = В лобби
discord-presence-in-progress = Матч в процессе
# === translations ===
tab-play = Игра
tab-replays = Повторы
tab-patches = Патчи
tab-settings = Настройки
play-no-game = Игра не выбрана
save-actions = Действия с сохранением
save-open-folder = Открыть папку
save-duplicate = Дублировать
save-rename = Переименовать
save-delete = Удалить
save-rename-confirm = Переименовать
save-delete-confirm = Удалить
save-action-cancel = Отмена
save-delete-prompt = Удалить { $name }?
save-name-placeholder = Новое имя
save-new = Новое сохранение
save-new-confirm = Создать
save-template-default = (по умолчанию)
empty-scanning-title = Сканирование библиотеки…
empty-scanning-body = Чтение ROM-файлов, сохранений и патчей.
empty-no-roms-title = ROM-файлы не найдены
empty-no-roms-body = Поместите ваши файлы .gba от Battle Network / Rockman EXE в:
empty-no-saves-title = Нет сохранений для этой игры
empty-no-saves-body = Поместите .sav для этой игры в:
empty-no-saves-body-web = Добавьте файл .sav для этой игры.
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = ошибка
play-no-patch = Без патча
play-version-placeholder = —
play-link-code = Код ссылки (оставьте пустым для случайного)
play-training = Тренировка
training-opponent-view = Отображение соперника
opponent-view-off = Выкл.
opponent-view-picture-in-picture = Картинка в картинке
opponent-view-stack-horizontally = Расположить горизонтально
opponent-view-stack-vertically = Расположить вертикально
training-swap = Поменять стороны
play-fight = В бой!
play-cancel = Отмена
play-status-connecting = Подключение к серверу подбора…
play-status-direct-connecting = Подключение к сопернику…
play-status-waiting-opponent = Ожидание соперника…
play-status-negotiating = Согласование…
play-status-failed = Сбой подключения
play-status-signaling-version-too-old = Эта версия Tango слишком старая для игры онлайн. Обновите Tango.
play-status-signaling-version-too-new = Сервер подбора устарел для этой версии Tango.
play-status-signaling-rejected = Сервер подбора отклонил подключение: { $reason }
play-status-signaling-unreachable = Не удалось связаться с сервером подбора: { $error }
play-status-signaling-failed = Сбой подбора: { $error }
play-status-peer-connection-failed = Не удалось подключиться к другому игроку: { $error }
play-status-negotiate-expected-hello = Другой игрок не отправил ожидаемое рукопожатие.
play-status-negotiate-version-too-old = Другой игрок использует более старую версию Tango.
play-status-negotiate-version-too-new = Другой игрок использует более новую версию Tango.
play-status-negotiate-failed = Произошла ошибка во время согласования: { $error }
lobby-waiting = Ожидание…
lobby-no-game = (игра не выбрана)
lobby-latency = Пинг: { $ms } мс
lobby-latency-direct = Пинг (напрямую): { $ms } мс
lobby-latency-relayed = Пинг (через ретранслятор): { $ms } мс
lobby-direct-host = Хостинг на UDP-порту: { $port }
lobby-direct-connect = Подключение через UDP: { $target }
lobby-handshake = Обмен настройками…
lobby-match-type = Тип матча
lobby-frame-delay-suggest = Предложить по пингу
lobby-no-match-types = (нет типов матча для этой игры)
lobby-pick-game-first = Сначала выберите игру
lobby-compat-ok = Совместимо — готов к игре.
lobby-compat-missing-game = Одна сторона не выбрала игру.
lobby-compat-missing-rom = Игра или патч не установлены с обеих сторон.
lobby-compat-fetching-patch = Загрузка патча для этого матча…
lobby-compat-fetching-patch-progress = Загрузка патча для этого матча… { $percent }%
lobby-compat-patch-failed = Не удалось загрузить патч для этого матча
lobby-compat-version-mismatch = Версии игры не совпадают (разные патч / ROM).
lobby-compat-sim-too-old = Сетевая игра изменилась после версии Tango вашего соперника — ему нужно обновиться.
lobby-compat-sim-too-new = Сетевая игра изменилась после вашей версии Tango — вам нужно обновиться.
lobby-compat-match-mismatch = Тип матча не совпадает.
lobby-game-mismatch = Игры не совпадают
lobby-game-mismatch-theirs = Игра соперника: { $game }.
lobby-ready = Готов
lobby-unready = Не готов
lobby-match-starting = Запуск…
lobby-blind-mine = Скрыть сборку
lobby-blind-peer-on = Соперник скрывает свою сборку.
lobby-blind-self-on = Вы скрываете свою сборку.
session-opponent = Сборка соперника
session-self = Моя сборка
session-dock-self = Закрепить мою сборку
session-dock-opponent = Закрепить сборку соперника
session-build-warning-title = У соперника недопустимая сборка
session-build-warning-show-violations = Показать нарушения
session-build-warning-hide-violations = Скрыть нарушения
session-stat-skew = Смещение
# Reconnect / data folder / save-view tabs
session-stat-lead = Опережение
session-results-victory = Победа!
session-results-defeat = Поражение
session-results-draw = Ничья
session-results-no-contest = Матч завершён
session-results-disconnected = Соперник отключился
session-results-no-rounds = Матч завершился до того, как был решён хотя бы один раунд.
session-results-vs = против { $nickname }
session-results-you = Вы
session-results-round = Раунд { $number }
session-results-draws = { $count ->
    [one] { $count } раунд завершился вничью
    [few] { $count } раунда завершились вничью
   *[many] { $count } раундов завершились вничью
}
session-results-watch-replay = Смотреть повтор
session-results-done = Готово
save-copy = Копировать
copied = Скопировано!
# Patch card editor
save-empty = В этом сохранении нет данных для этого вида.
replays-filter-all-games = Все игры
replays-filter-any-time = За всё время
replays-filter-past-day = Последние 24 часа
replays-filter-past-week = За последнюю неделю
replays-filter-past-month = За последний месяц
replays-filter-past-year = За последний год
replays-filter-search-placeholder = Поиск повторов…
replays-analyzing = Анализ повтора…
replays-show-incomplete = Показывать неполные
replays-direct-marker = (прямое)
replays-watch = Смотреть
replays-export = Экспортировать
replays-export-progress = Рендеринг…
replays-export-cancel = Отмена
replays-export-cancelling = Отмена…
replays-export-success = Рендер завершён.
replays-export-error = Сбой рендера: { $error }
replays-export-no-ffmpeg = нужен ffmpeg. Установите его и попробуйте снова.
replays-export-no-rounds = не выбраны раунды для экспорта
replays-export-open = Открыть видео
replays-export-scale = Масштаб
replays-export-scale-raw = без обработки
replays-export-twosided = Двусторонний
replays-export-rounds = Раунды:
replays-export-setup = Подготовка
replays-export-rounds-analyzing = Раунды: анализ матча…
replays-export-save-as = Сохранить как…
playback-close = Закрыть
playback-play = Воспроизвести
playback-pause = Пауза
playback-next-frame = Следующий кадр
playback-speed = Скорость
playback-speed-custom-screen = 2× во время экрана Custom любого игрока
playback-input-display = Отображение ввода (I)
playback-clip-start = Отметить начало клипа
playback-clip-end = Отметить конец клипа
playback-clip-clear = Сбросить метки клипа
playback-clip-export = Экспортировать клип
playback-disconnect = Отключиться
playback-disconnect-prompt = Отключиться от этого матча?
playback-disconnect-detail = Вы завершите матч с соперником.
playback-cancel = Отмена
playback-reconnecting = Соединение потеряно
playback-reconnecting-detail = Переподключение…
playback-priming-match = Запуск матча…
playback-priming-match-detail = Обе игры загружаются до боя.
playback-priming-peer = Ожидание соперника…
playback-priming-peer-detail = Его игра ещё запускается.
playback-priming-replay = Запуск повтора…
playback-priming-replay-detail = Игры загружаются до боя.
playback-priming-elapsed = { $secs } с
replays-select-prompt = Выберите повтор.
replays-streamer-hidden = История HP и чипов скрыта в режиме стримера.
replays-streamer-show = Показать
replays-queue-add = Добавить в очередь
replays-queue-count = { $n } в очереди
replays-queue-play = Воспроизвести очередь
replays-queue-clear = Очистить очередь
replays-queue-missing = Файл повтора отсутствует
replays-queue-up-next = Далее: { $n }
playback-queue-autoplay = Автовоспроизведение следующего в очереди
replays-scanning = Сканирование повторов…
play-opponent = Соперник
replays-round-count = { $count ->
    [one] 1 раунд
    [few] { $count } раунда
   *[many] { $count } раундов
}
replays-incomplete = неполный
play-you = Вы
patches-refresh = Обновить
patches-refreshing = Обновление…
patches-refresh-failed = Сбой обновления: { $error }
patches-install = Установить
patches-uninstall = Удалить
patches-installed = Установлено
patches-cancel = Отменить загрузку
replays-patch-downloading = Загрузка патча для этого повтора…
replays-patch-downloading-progress = Загрузка патча для этого повтора… { $percent }%
replays-patch-download-failed = Не удалось загрузить патч для этого повтора
replays-watch-in-lobby = Выйдите из лобби, чтобы посмотреть повтор.
patches-downloading = Загрузка…
patches-downloading-progress = Загрузка… { $percent }%
patches-download-failed = Сбой загрузки
patches-retry = Повторить
patches-reveal-package = Показать пакет
patches-open-folder = Открыть папку
patches-favorite = В избранное
patches-unfavorite = Убрать из избранного
patches-search-placeholder = Поиск патчей…
patches-filter-all = Все
patches-filter-installed = Установленные
patches-filter-available = Доступные
patches-select-prompt = Выберите патч.
patches-scanning = Сканирование патчей…
patches-readme-placeholder = У этого патча нет README.
patches-details-authors = Авторы:
patches-details-license = Лицензия:
    .all-rights-reserved = Все права защищены
patches-details-source = Сайт:
patches-details-games = Поддерживаемые игры:
patches-netplay-compatibility = Совместимость netplay:
patches-netplay-isolated = Только эта версия
patches-netplay-vanilla = Играет с непропатченной игрой
patches-netplay-group = Играет с: { $group }
settings-section-general = Общие
settings-section-graphics = Графика
settings-section-netplay = Сетевая игра
settings-section-audio = Звук
settings-volume = Громкость
settings-nickname = Ник
settings-language = Язык
settings-streamer-mode = Режим стримера
settings-section-about = О программе
settings-about-made-with = Создано с помощью
settings-about-show = Авторы и лицензии
about-credits = Авторы
about-credits-note = Кто создал Tango
about-font = Шрифт
about-no-license = Лицензия не указана
about-no-license-file = В пакете нет файла лицензии. Его лицензия указана выше.
settings-section-input = Управление
settings-input-press-key = Нажмите клавишу
settings-input-press-button = Нажмите кнопку
settings-input-add-key = Добавить клавишу
settings-input-add-button = Добавить кнопку
settings-input-remove = Убрать { $input }
settings-input-reset = Сбросить управление
settings-input-keyboard = Клавиатура
settings-input-controller = Геймпад
input-key-move = Перемещение
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = Start
input-key-select = Select
input-key-mic = Дуть в микрофон
input-key-speed-up = Ускорение
input-key-setups = Показать сборки
input-gamepad-south = Нижняя кнопка
input-gamepad-east = Правая кнопка
input-gamepad-west = Левая кнопка
input-gamepad-north = Верхняя кнопка
input-gamepad-dpad = Крестовина { $arrow }
input-gamepad-left-stick = Л. стик { $arrow }
input-gamepad-right-stick = П. стик { $arrow }
input-gamepad-touchpad = Тачпад
settings-theme = Тема оформления
settings-theme-dark = Тёмная
settings-theme-light = Светлая
settings-accent = Акцентный цвет
settings-accent-tango-green = Зелёный Tango
settings-accent-megaman-blue = Синий MegaMan
settings-accent-protoman-red = Красный ProtoMan
settings-accent-roll-pink = Розовый Roll
settings-accent-gutsman-yellow = Жёлтый GutsMan
settings-accent-bass-purple = Фиолетовый Bass
settings-group-patches = Патчи
settings-matchmaking-endpoint = Точка окончания матча
settings-data-folder = Папка данных
settings-data-folder-change = Изменить…
settings-files = Файлы
files-add = Добавить файлы…
files-download = Скачать
files-added = Добавлено. ROM: { $roms } · Сохранения: { $saves } · Повторы: { $replays }
files-unknown = Не ROM, не сохранение и не повтор: { $count }
welcome-step-roms-description-web = Выберите ROM Battle Network / Rockman EXE (.gba, .nds). Этот браузер сохранит их.
welcome-step-roms-description-mobile = Выберите ROM Battle Network / Rockman EXE (.gba, .nds). Tango сохранит копию каждого.
settings-patch-repo = Репозитория Патчей
settings-enable-patch-autoupdate = Включить авто обновление
settings-allow-prerelease-upgrades = Учитывать предварительные версии при проверке
settings-netplay-frame-delay = Задержка кадров
settings-use-relay = Использовать сервер-ретранслятор
settings-use-relay-auto = Автоматически
settings-use-relay-always = Всегда
settings-use-relay-never = Никогда
settings-window-size = Размер окна
settings-fullscreen = Полноэкранный режим
settings-video-filter = Видео фильтр
    .null = Ничего
    .hq2x = hq2x
    .hq3x = hq3x
    .hq4x = hq4x
    .mmpx = MMPX
settings-ui-scale = Масштаб интерфейса
settings-fractional-scaling = Дробное масштабирование
settings-ds-screen-stacking = Расположение
settings-ds-screen-stacking-horizontal = Горизонтально
settings-ds-screen-stacking-vertical = Вертикально
settings-ds-screen-stacking-primary-only = Только основной экран
settings-ds-primary-screen = Основной экран
settings-ds-primary-screen-upper = Верхний экран
settings-ds-primary-screen-touch = Сенсорный экран
settings-hide-emulator-border = Скрыть рамку эмулятора
updater-latest-version = Последняя версия: { $version }
updater-checking = Проверка обновлений…
updater-available = Доступна версия Tango v{ $version }.
updater-update-now = Обновить сейчас
updater-not-now = Не сейчас
updater-up-to-date = v{ $version } (актуальная)
updater-updating = Обновление до Tango v{ $version }…
updater-failed = Не удалось обновить до Tango v{ $version }.
welcome-title = Добро пожаловать в Tango!
welcome-subtitle = Осталось пару шагов до начала игры.
welcome-continue = Я Готов!
welcome-step-roms = Добавьте свои ROM
welcome-step-roms-description = Поместите ваши файлы .gba от Battle Network / Rockman EXE в:
welcome-step-roms-detected = Обнаружено { $count } ROM.
welcome-step-nickname = Задайте свой ник
welcome-step-nickname-description = Можно изменить в любой момент в Настройках.
# Auto Battle Data editor
welcome-open-folder = Открыть папку
welcome-roms-needed = Добавьте хотя бы один ROM, чтобы продолжить.
rescan = Пересканировать
save-review = Просмотреть
save-tab-navicust = NaviCust
save-tab-folder = Папка
save-tab-patch-cards = Мод карты
save-tab-auto-battle-data = Данные автобоя
save-file = Файл { $num }
folder-group = Группировать по чипу
folder-group-short = Группировать
save-copy-image = Копировать как изображение
save-edit = Изменить
save-edit-save = Сохранить
save-edit-cancel = Отмена
folder-edit-folder = Папка
folder-class-standard = Стандарт
folder-count-chips = Чипы
folder-count-navi = Нави
folder-count-mega = Мега
folder-count-giga = Гига
folder-count-dark = Дарк
folder-count-regular = Reg
folder-count-tag = Tag
folder-count-run = MB
folder-count-slot-in = Слот-ин
build-chip-unknown = Чип №{ $id }
build-patch-card-unknown = Мод-карта №{ $id }
build-navicust-part-unknown = Деталь NaviCust №{ $id }
build-violation-navicust-materialization = Материализованная сетка NaviCust не соответствует установленным деталям.
build-violation-chip-illegal-for-program-deck = Недопустимый программный чип для этого слота колоды.
build-violation-program-deck-exceeds-memory = Проводная колода использует { $used }MB при ёмкости { $limit }MB.
build-violation-slot-in-chip-exceeds-memory = Этот чип SLOT IN использует { $used }MB; предел — { $limit }MB.
build-violation-program-deck-missing-navi = В программной колоде нет допустимого чипа Нави.
build-violation = { $subject }: { $reason }
build-violation-patch-cards-exceed-memory = Общая память мод-карт: { $used } МБ; предел — { $limit } МБ.
build-violation-patch-card4-wrong-slot-reason = Установлена в слот мод-карты { $actual_slot }; должна находиться в { $expected_slot }.
build-violation-patch-card4-not-in-catalog-reason = Слот мод-карты { $actual_slot } отсутствует в каталоге этой игры.
build-violation-folder-not-full = { $required ->
    [one] В папке { $used } из { $required } необходимого чипа.
   *[other] В папке { $used } из { $required } необходимых чипов.
}
build-violation-chip-illegal-for-game = Нет в этом издании игры.
build-violation-chip-other-version = Из версии { $other }; недопустимо в версии { $version }.
build-violation-chip-code-unavailable = Этот код недоступен для этого чипа.
build-violation-too-many-copies-of-chip = { $used ->
    [one] Установлена { $used } копия; лимит — { $limit }.
    [few] Установлены { $used } копии; лимит — { $limit }.
   *[other] Установлено { $used } копий; лимит — { $limit }.
}
build-violation-too-many-navi-chips = { $used ->
    [one] В папке { $used } Нави-чип; лимит — { $limit }.
    [few] В папке { $used } Нави-чипа; лимит — { $limit }.
   *[other] В папке { $used } Нави-чипов; лимит — { $limit }.
}
build-violation-too-many-mega-chips = { $used ->
    [one] В папке { $used } Мега-чип; лимит — { $limit }.
    [few] В папке { $used } Мега-чипа; лимит — { $limit }.
   *[other] В папке { $used } Мега-чипов; лимит — { $limit }.
}
build-violation-too-many-giga-chips = { $used ->
    [one] В папке { $used } Гига-чип; лимит — { $limit }.
    [few] В папке { $used } Гига-чипа; лимит — { $limit }.
   *[other] В папке { $used } Гига-чипов; лимит — { $limit }.
}
build-violation-too-many-dark-chips = { $used ->
    [one] В папке { $used } Дарк-чип; лимит — { $limit }.
    [few] В папке { $used } Дарк-чипа; лимит — { $limit }.
   *[other] В папке { $used } Дарк-чипов; лимит — { $limit }.
}
build-violation-regular-chip-exceeds-memory = Reg-чип занимает { $used }MB; лимит — { $limit }MB.
build-violation-tag-chips-exceed-memory = Tag-чипы занимают { $used }MB; лимит — { $limit }MB.
build-violation-navicust-invalid-shape-reason = Размещено в сетке с недопустимой формой.
save-edit-sort = Сортировка
save-edit-clear = Очистить всё
folder-sort-id = ID
folder-sort-name = Название
folder-sort-code = Код
folder-sort-attack = Атака
folder-sort-ap = AP
folder-sort-element = Элемент
folder-sort-mb = MB
folder-sort-hp = HP
folder-sort-sp = SP
navi-base-hp = HP
navi-buster-attack = Атака
navi-buster-rapid = Скорострельность
navi-buster-charge = Заряд
navicust-edit-grid = NaviCust
navicust-edit-rotate = Повернуть
navicust-edit-compress = Сжать
navicust-edit-uncompress = Разжать
navicust-board = Поле
navicust-command-line = Командная строка
navicust-plus-part = Плюс-деталь
navicust-out-of-bounds = За пределами
navicust-color = Цвет
navicust-size = Размер
navicust-in-hand = В руке
navicust-put-away = Убрать
navicust-click-to-put-away = Нажмите, чтобы убрать
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = Название
patch-card-sort-mb = MB
patch-card4-none = Нет
mod-card-max-hp = Макс. HP +{ $amount }
mod-card-buster-attack = Атака бастера { $level }
mod-card-b-button = Кнопка B: { $shot }
mod-card-b-charge = B с зарядом: { $shot }
mod-card-b-left = B + ←: { $shot }
mod-card-custom = Custom +{ $amount }
mod-card-mega-folder = Мега чипы +{ $amount }
mod-card-giga-folder = Гига чипы +{ $amount }
mod-card-triple-supporter = Triple Supporter
mod-card-full-synchro = Full Synchro
mod-card-all-guard = All Guard
mod-card-panel-step = { $panel ->
    [broken] Шаг: сломанная панель
    [cracked] Шаг: треснувшая панель
    [metal] Шаг: металлическая панель
   *[holy] Шаг: священная панель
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
    [red] Красный MegaMan
    [yellow] Жёлтый MegaMan
    [white] Белый MegaMan
   *[green] Зелёный MegaMan
}
mod-card-pet-menu = { $color ->
    [blue] Меню PET: синее
    [pink] Меню PET: розовое
    [green] Меню PET: зелёное
   *[black] Меню PET: чёрное
}
mod-card-shot = { $shot ->
    [zap-ring] Zap Ring
    [water-gun] Водяной пистолет
    [flower] Цветок
    [reflect] Отражение
    [guts-machine-gun] Guts Machine Gun
    [trap] Случайный чип-ловушка
    [cracked-panel] Треснувшая панель
    [poison-panel] Ядовитая панель
    [grass-panel] Травяная панель
   *[ice-panel] Ледяная панель
}
mod-card-bug = { $bug ->
    [confused] Начинает бой в замешательстве
    [auto-move] Сам движется вперёд
    [hp] Баг HP
    [custom-hp] Баг HP на экране Custom
    [custom-less] Custom −1
   *[poison-step] Шаг: ядовитая панель
}
auto-battle-data-secondary-standard-chips = Стандартные чипы (второстепенные)
auto-battle-data-standard-chips = Стандартные чипы
auto-battle-data-mega-chips = Мега чипы
auto-battle-data-giga-chip = Гига чип
auto-battle-data-combos = Комбо
auto-battle-data-program-advance = Продвинутые программы
auto-battle-data-edit-used = Использовано
auto-battle-data-edit-secondary = Втор.
save-tab-program-deck = Колода программ
save-tab-party = Отряд
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = Слот-ин { $max }MB
party-partners = Напарники
party-in-party = Уже в отряде
party-free = Свободно
party-needs-slots = { $count ->
    [one] Нужен { $count } слот
    [few] Нужно { $count } слота
   *[other] Нужно { $count } слотов
}
bn5ds-leader = Лидер
bn5ds-team-none = (нет)
bn5ds-chip-attack = Чип
bn5ds-partycust-empty = Нет программ
build-violation-partycust-gauge = { $used ->
    [one] Шкала настройщика использует { $used } блок; предел — { $limit }.
    [few] Шкала настройщика использует { $used } блока; предел — { $limit }.
   *[other] Шкала настройщика использует { $used } блоков; предел — { $limit }.
}
build-violation-partycust-gauge-with-program = { $cost ->
    [one] Эта программа занимает { $cost } блок; всего занято { $used }; предел — { $limit }.
    [few] Эта программа занимает { $cost } блока; всего занято { $used }; предел — { $limit }.
   *[other] Эта программа занимает { $cost } блоков; всего занято { $used }; предел — { $limit }.
}
build-violation-partycust-copies = { $used ->
    [one] Установлена { $used } копия; предел — { $limit }.
    [few] Установлены { $used } копии; предел — { $limit }.
   *[other] Установлено { $used } копий; предел — { $limit }.
}
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = Выберите игру
play-saves-count = { $count ->
    [one] { $count } сохранение
    [few] { $count } сохранения
   *[other] { $count } сохранений
}
play-no-rom = ROM не найден
play-patch = Патч
play-version = Версия
play-solo = Играть одному
save-error-empty = Введите имя.
save-error-invalid = Это имя нельзя использовать.
save-error-exists = Сохранение с таким именем уже есть.
save-error-failed = Не получилось: { $error }
hint-move = Перемещение
hint-choose = Выбрать
hint-back = Назад
hint-close = Закрыть
hint-cancel = Отмена
hint-game = Выбрать игру
hint-tab = Сменить вкладку
hint-copy = Копировать
session-resume = Продолжить
session-quit = Выйти из игры
session-failed = Не удалось запустить игру
session-failed-close = ОК
hint-menu = Меню
replay-seek = Перемотка
replay-controls = Управление
replay-key-space = Пробел
replay-stop = Остановить просмотр
replay-missing-rom = В библиотеке нет нужной игры.
hint-setting = Изменить настройку
lobby-is-ready = Готов
lobby-not-ready = Не готов
lobby-code-label = Код связи
lobby-send-code = Отправьте его сопернику.
lobby-copy = Копировать
lobby-copied = Скопировано
lobby-match = Матч
lobby-link = Связь
lobby-not-connected = Нет связи
lobby-on = Вкл.
lobby-off = Выкл.
hint-drop = Отпустить
hint-place = Поставить
hint-replace = Заменить
hint-regular = Регулярный
hint-tag = Тег
hint-reorder = Переместить
hint-remove = Убрать
hint-pick-up = Взять
hint-put-in = Вставить
hint-take = Взять
hint-add = Добавить
edit-navi = Нави
edit-search = Поиск…
edit-card-installed = Установлена
edit-card-needs = Нужно { $mb }MB
edit-library = Библиотека
edit-cards = Карты
edit-not-legal = Эта сборка нарушает правила игры.
edit-other-versions = Показать чипы других версий
edit-cant-save = Нельзя сохранить: { $problem }
edit-save-anyway-title = Эта сборка нарушает правила игры. Всё равно сохранить?
edit-save-anyway-body = В матче соперник узнает, что ваша сборка недопустима, и сможет увидеть почему.
edit-save-anyway = Всё равно сохранить
edit-no-regular = В этой игре нет регулярного чипа.
edit-no-tag = В этой игре нет тег-чипов.
edit-tag-not-regular = Тег-чип не может быть регулярным.
edit-regular-not-tag = Регулярный чип не может быть тег-чипом.
edit-navicust-full = NaviCust заполнен.
edit-folder-full = Папка заполнена.
edit-add-chips = Добавить чипы
edit-no-chips-found = Чипы не найдены.
edit-no-cards-found = Карты не найдены.
edit-no-programs-found = Программы не найдены.
edit-all = Все
edit-part-doesnt-fit = Сюда не помещается.
edit-not-saved = Сохранение не записано: { $error }
edit-discard-title = Отменить изменения?
edit-discard = Отменить
edit-keep-editing = Продолжить
hint-switch = Вкл./выкл.
hint-count = Счёт
hint-type-count = Ввести число
hint-zero = Обнулить
edit-slot = Слот
edit-effects = Эффекты
edit-bugs = Баги
edit-slots = Слоты
edit-empty = Пусто
edit-up = Вверх
edit-down = Вниз
edit-cost = Стоимость
edit-programs = Программы
edit-solid-parts = Сплошные детали
edit-plus-parts = Плюс-детали
edit-file = Файл
edit-armor = Броня
edit-style = Стиль
edit-style-off-color = Слишком много деталей чужого цвета
edit-ex-code = EX-код
edit-ex-code-none = Нет
edit-part-copies = Другие её копии не поместятся в таком же сжатом виде.
navicust-bug = { $bug ->
    [movement] Баг движения
    [hp] Баг HP
    [custom-hp] Баг HP на экране Custom
    [panel] Баг панелей
    [buster] Баг бастера
    [shot] Баг выстрела на B
    [gauge] Медленная шкала Custom
    [encounters] Больше встреч
    [support] Нет нави поддержки
    [result] Только зенни
    [auto-chips] Чипы тратятся сами
    [poison-step] Шаги оставляют ядовитые панели
    [half-hp] HP вдвое меньше
   *[custom] Custom −{ $amount }
}
replays-chart-none = Для этого повтора нет графика HP.
link-connection = Соединение
link-jitter = Джиттер
link-seat = Место
link-round-trip = Пинг
link-rollback = Глубина отката
link-speed = Скорость
