# Everything Tango says, in this language.

# Window
# Endonym for this locale; shown in the language picker.
LANGUAGE = 繁體中文（台灣、香港、澳門）
window-title = Tango
# Tooltip on the top bar's close button (fullscreen only).
window-quit = 結束 Tango
# Crash handler dialogs (parent process)
crash = 糟糕，Tango 遇到錯誤並已當機！

    回報此當機時，請附上以下記錄檔：

    { $path }
crash-no-log = 糟糕，Tango 遇到錯誤並已當機！

    { $error }
# Discord rich presence
discord-presence-looking = 正在尋找對戰
discord-presence-in-single-player = 單人遊戲中
discord-presence-in-lobby = 大廳中
discord-presence-in-progress = 對戰進行中
# Top-bar tabs
tab-play = 對戰
tab-replays = 重播
tab-patches = 補丁
tab-settings = 設定
# Play selectors
play-no-game = 未選擇遊戲
save-actions = 存檔操作
# Save management
save-open-folder = 開啟資料夾
save-duplicate = 建立副本
save-rename = 重新命名
save-delete = 刪除
save-rename-confirm = 重新命名
save-delete-confirm = 刪除
save-action-cancel = 取消
save-delete-prompt = 刪除 { $name }？
save-name-placeholder = 新名稱
save-new = 新增存檔
save-new-confirm = 建立
save-template-default = （預設）
empty-scanning-title = 正在掃描遊戲庫…
empty-scanning-body = 正在讀取 ROM、存檔與補丁。
# Empty-state hints
empty-no-roms-title = 找不到遊戲 ROM
empty-no-roms-body = 將你的 Battle Network / Rockman EXE .gba 檔案放入：
empty-no-saves-title = 此遊戲沒有存檔檔案
empty-no-saves-body = 將此遊戲的 .sav 檔案放入：
empty-no-saves-body-web = 新增此遊戲的 .sav 檔案。
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = 失敗
play-no-patch = 無補丁
play-version-placeholder = —
# Play bottom strip
play-link-code = 連線代碼（留空則隨機產生）
play-training = 訓練
training-opponent-view = 對手畫面顯示
opponent-view-off = 關閉
opponent-view-picture-in-picture = 子母畫面
opponent-view-stack-horizontally = 水平排列
opponent-view-stack-vertically = 垂直排列
training-swap = 交換位置
play-fight = 戰鬥
play-cancel = 離開
play-status-connecting = 正在連線至配對伺服器…
play-status-direct-connecting = 正在連線至對手…
play-status-waiting-opponent = 正在等待對手…
play-status-negotiating = 正在協商…
play-status-failed = 連線失敗
play-status-signaling-version-too-old = 此版本的 Tango 過舊，無法進行連線對戰。請更新 Tango。
play-status-signaling-version-too-new = 配對伺服器版本過舊，不支援此版本的 Tango。
play-status-signaling-rejected = 配對伺服器拒絕了連線：{ $reason }
play-status-signaling-unreachable = 無法連線至配對伺服器：{ $error }
play-status-signaling-failed = 配對失敗：{ $error }
play-status-peer-connection-failed = 無法連線至對方：{ $error }
play-status-negotiate-expected-hello = 對方未傳送預期的交握訊息。
play-status-negotiate-version-too-old = 對方執行的是較舊版本的 Tango。
play-status-negotiate-version-too-new = 對方執行的是較新版本的 Tango。
play-status-negotiate-failed = 協商過程中發生錯誤：{ $error }
lobby-waiting = 等待中…
lobby-no-game = （未選擇遊戲）
lobby-latency = 延遲：{ $ms } 毫秒
lobby-latency-direct = 延遲（直連）：{ $ms } 毫秒
lobby-latency-relayed = 延遲（中繼）：{ $ms } 毫秒
lobby-direct-host = 正在 UDP 連接埠監聽：{ $port }
lobby-direct-connect = 正在透過 UDP 連線：{ $target }
lobby-handshake = 正在交換設定…
lobby-match-type = 對戰類型
lobby-frame-delay-suggest = 根據延遲建議
lobby-no-match-types = （此遊戲沒有可用的對戰類型）
lobby-pick-game-first = 請先選擇遊戲
lobby-compat-ok = 相容 — 可以開始對戰。
lobby-compat-missing-game = 有一方尚未選擇遊戲。
lobby-compat-missing-rom = 雙方並未都安裝該遊戲或補丁。
lobby-compat-fetching-patch = 正在下載本場對戰的補丁…
lobby-compat-fetching-patch-progress = 正在下載本場對戰的補丁… { $percent }%
lobby-compat-patch-failed = 無法下載本場對戰的補丁
lobby-compat-version-mismatch = 遊戲版本不一致（補丁 / ROM 不同）。
lobby-compat-sim-too-old = 本遊戲的連線對戰在對方的 Tango 版本之後有所變更 — 對方需要更新。
lobby-compat-sim-too-new = 本遊戲的連線對戰在你的 Tango 版本之後有所變更 — 你需要更新。
lobby-compat-match-mismatch = 對戰類型不一致。
lobby-game-mismatch = 雙方的遊戲不一致
lobby-game-mismatch-theirs = 對手使用的是 { $game }。
lobby-ready = 準備
lobby-unready = 取消準備
lobby-match-starting = 開始中…
lobby-blind-mine = 隱藏配置
lobby-blind-peer-on = 對手正在隱藏其配置。
lobby-blind-self-on = 你正在隱藏自己的配置。
session-opponent = 對手配置
session-self = 我的配置
session-dock-self = 停靠我的配置
session-dock-opponent = 停靠對手配置
session-build-warning-title = 對手的配置無效
session-build-warning-show-violations = 查看違規項目
session-build-warning-hide-violations = 隱藏違規項目
session-stat-skew = 時鐘偏移
session-stat-lead = 領先
session-results-victory = 勝利！
session-results-defeat = 敗北
session-results-draw = 平手
session-results-no-contest = 對戰結束
session-results-disconnected = 對手已中斷連線
session-results-no-rounds = 對戰在分出任何回合勝負前就已結束。
session-results-vs = vs { $nickname }
session-results-you = 你
session-results-round = 第 { $number } 回合
session-results-draws = { $count } 個回合以平手作收
session-results-watch-replay = 觀看重播
session-results-done = 完成
# Folder pane
save-copy = 複製
copied = 已複製！
# Common
save-empty = 此存檔沒有此檢視的資料。
# Replays
replays-filter-all-games = 所有遊戲
replays-filter-any-time = 任何時間
replays-filter-past-day = 過去 24 小時
replays-filter-past-week = 過去一週
replays-filter-past-month = 過去一個月
replays-filter-past-year = 過去一年
replays-filter-search-placeholder = 搜尋重播…
replays-analyzing = 正在分析重播…
replays-show-incomplete = 顯示未完成
replays-direct-marker = （直連）
replays-watch = 觀看
replays-export = 算繪
replays-export-progress = 正在算繪…
replays-export-cancel = 取消
replays-export-cancelling = 正在取消…
replays-export-success = 算繪完成。
replays-export-error = 算繪失敗：{ $error }
replays-export-no-ffmpeg = 需要 ffmpeg。請安裝後再試一次。
replays-export-no-rounds = 未選擇要匯出的回合
replays-export-open = 開啟算繪檔案
replays-export-scale = 縮放
replays-export-scale-raw = 原始
replays-export-twosided = 雙方視角
replays-export-rounds = 回合：
replays-export-setup = 準備
replays-export-rounds-analyzing = 回合：正在分析對戰…
replays-export-save-as = 另存新檔…
playback-close = 關閉
playback-play = 播放
playback-pause = 暫停
playback-next-frame = 下一影格
playback-speed = 速度
playback-speed-custom-screen = 任一方處於自訂畫面時 2× 速
playback-input-display = 輸入顯示 (I)
playback-clip-start = 標記剪輯起點
playback-clip-end = 標記剪輯終點
playback-clip-clear = 清除剪輯標記
playback-clip-export = 匯出剪輯
playback-disconnect = 中斷連線
playback-disconnect-prompt = 要從此對戰中斷連線嗎？
playback-disconnect-detail = 你將結束與對手的對戰。
playback-cancel = 取消
playback-reconnecting = 連線已中斷
playback-reconnecting-detail = 正在重新連線…
playback-priming-match = 正在開始對戰…
playback-priming-match-detail = 兩邊的遊戲正在啟動到戰鬥畫面。
playback-priming-peer = 正在等待對手…
playback-priming-peer-detail = 對方的遊戲仍在啟動。
playback-priming-replay = 正在開始重播…
playback-priming-replay-detail = 遊戲正在啟動到戰鬥畫面。
playback-priming-elapsed = { $secs } 秒
replays-select-prompt = 選擇一個重播。
replays-streamer-hidden = HP 與晶片記錄在實況模式下隱藏。
replays-streamer-show = 顯示
replays-queue-add = 加入佇列
replays-queue-count = 佇列中 { $n } 個
replays-queue-play = 播放佇列
replays-queue-clear = 清空佇列
replays-queue-missing = 找不到重播檔案
replays-queue-up-next = 接下來 { $n } 個
playback-queue-autoplay = 自動播放佇列中的下一個
replays-scanning = 正在掃描重播…
play-opponent = 對手
replays-round-count = { $count } 個回合
replays-incomplete = 未完成
play-you = 自己
patches-refresh = 重新整理
patches-refreshing = 正在重新整理…
patches-refresh-failed = 重新整理失敗：{ $error }
patches-install = 安裝
patches-uninstall = 解除安裝
patches-installed = 已安裝
patches-cancel = 取消下載
replays-patch-downloading = 正在下載此重播的補丁…
replays-patch-downloading-progress = 正在下載此重播的補丁… { $percent }%
replays-patch-download-failed = 無法下載此重播的補丁
replays-watch-in-lobby = 離開大廳後才能觀看重播。
patches-downloading = 正在下載…
patches-downloading-progress = 正在下載… { $percent }%
patches-download-failed = 下載失敗
patches-retry = 重試
patches-reveal-package = 顯示補丁包
patches-open-folder = 開啟資料夾
patches-favorite = 收藏
patches-unfavorite = 取消收藏
patches-search-placeholder = 搜尋補丁…
patches-filter-all = 全部
patches-filter-installed = 已安裝
patches-filter-available = 可用
patches-select-prompt = 選擇一個補丁。
patches-scanning = 正在掃描補丁…
patches-readme-placeholder = 此補丁沒有 README。
patches-details-authors = 作者：
patches-details-license = 授權：
patches-details-source = 來源：
patches-details-games = 支援的遊戲：
patches-netplay-compatibility = 連線相容性：
patches-netplay-isolated = 僅限此版本
patches-netplay-vanilla = 可與無補丁的遊戲對戰
patches-netplay-group = 可與以下對戰：{ $group }
# Settings panel
settings-section-general = 一般
settings-section-graphics = 圖形
settings-section-netplay = 連線對戰
settings-section-audio = 音訊
settings-volume = 音量
settings-nickname = 暱稱
settings-language = 語言
settings-streamer-mode = 實況模式
settings-section-about = 關於
settings-about-made-with = 使用的軟體
settings-about-show = 致謝與授權
about-credits = 致謝
about-credits-note = Tango 的製作者
about-font = 字型
about-no-license = 未載明授權
about-no-license-file = 此套件未附授權檔案。其授權即上方所列的授權。
settings-section-input = 操作
settings-input-press-key = 請按下按鍵
settings-input-press-button = 請按下手把按鈕
settings-input-add-key = 新增按鍵
settings-input-add-button = 新增手把按鈕
settings-input-remove = 移除 { $input }
settings-input-reset = 重設操作設定
settings-input-keyboard = 鍵盤
settings-input-controller = 手把
input-key-move = 移動
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = Start
input-key-select = Select
input-key-mic = 對著麥克風吹氣
input-key-speed-up = 快轉
input-key-setups = 顯示配置
input-gamepad-south = 下方按鈕
input-gamepad-east = 右側按鈕
input-gamepad-west = 左側按鈕
input-gamepad-north = 上方按鈕
input-gamepad-dpad = 十字鍵 { $arrow }
input-gamepad-left-stick = 左搖桿 { $arrow }
input-gamepad-right-stick = 右搖桿 { $arrow }
input-gamepad-touchpad = 觸控板
settings-theme = 主題
settings-theme-dark = 深色
settings-theme-light = 淺色
settings-accent = 強調色
settings-accent-tango-green = 探戈綠
settings-accent-megaman-blue = 洛克人藍
settings-accent-protoman-red = 布魯斯紅
settings-accent-roll-pink = 羅爾粉紅
settings-accent-gutsman-yellow = 氣力人黃
settings-accent-bass-purple = 佛魯特紫
settings-group-patches = 補丁
settings-matchmaking-endpoint = 配對伺服器位址
settings-data-folder = 資料夾
settings-data-folder-change = 變更…
settings-files = 檔案
files-add = 新增檔案…
files-download = 下載
files-added = 已新增。ROM：{ $roms } · 存檔：{ $saves } · 重播：{ $replays }
files-unknown = 不是 ROM、存檔或重播的檔案：{ $count }
welcome-step-roms-description-web = 選擇你的 Battle Network / Rockman EXE ROM（.gba、.nds）。它們會保存在此瀏覽器中。
welcome-step-roms-description-mobile = 選擇你的 Battle Network / Rockman EXE ROM（.gba、.nds）。Tango 會為每個檔案保留一份副本。
settings-patch-repo = 補丁儲存庫
settings-enable-patch-autoupdate = 在背景自動更新補丁
settings-allow-prerelease-upgrades = 檢查應用程式更新時包含預先發行版本
settings-netplay-frame-delay = 影格延遲
settings-use-relay = 使用中繼伺服器
settings-use-relay-auto = 自動
settings-use-relay-always = 總是
settings-use-relay-never = 從不
settings-window-size = 視窗大小
settings-fullscreen = 全螢幕
settings-video-filter = 影片濾鏡
settings-ui-scale = UI 縮放
settings-fractional-scaling = 分數縮放
settings-ds-screen-stacking = 螢幕排列
settings-ds-screen-stacking-horizontal = 水平
settings-ds-screen-stacking-vertical = 垂直
settings-ds-screen-stacking-primary-only = 僅主螢幕
settings-ds-primary-screen = 主螢幕
settings-ds-primary-screen-upper = 上螢幕
settings-ds-primary-screen-touch = 觸控螢幕
settings-hide-emulator-border = 隱藏模擬器邊框
updater-latest-version = 最新版本：{ $version }
updater-checking = 正在檢查更新…
updater-available = Tango v{ $version } 現已推出。
updater-update-now = 立即更新
updater-not-now = 以後再說
updater-up-to-date = v{ $version }（最新版）
updater-updating = 正在更新至 Tango v{ $version }…
updater-failed = 無法更新至 Tango v{ $version }。
# Welcome screen
welcome-title = 歡迎使用 Tango！
welcome-subtitle = 開始遊玩前，你只需完成幾個步驟。
welcome-continue = 繼續
welcome-step-roms = 新增你的 ROM
welcome-step-roms-description = 將你的 Battle Network / Rockman EXE .gba 檔案放入：
welcome-step-roms-detected = 偵測到 { $count } 個 ROM。
welcome-step-nickname = 設定你的暱稱
welcome-step-nickname-description = 你可以隨時在設定中變更。
welcome-open-folder = 開啟 ROM 資料夾
welcome-roms-needed = 繼續前請至少新增一個 ROM。
# Common actions
rescan = 重新掃描
save-review = 檢視
save-tab-navicust = 領航客製
save-tab-folder = 卡組
save-tab-patch-cards = 改造卡
save-tab-auto-battle-data = 自動戰鬥資料
save-file = 檔案{ $num }
folder-group = 依晶片分組
folder-group-short = 分組
save-copy-image = 複製為圖片
save-edit = 編輯
save-edit-save = 儲存
save-edit-cancel = 取消
folder-edit-folder = 卡組
folder-class-standard = 標準
folder-count-chips = 晶片
folder-count-navi = 領航員
folder-count-mega = MEGA
folder-count-giga = GIGA
folder-count-dark = 黑暗
folder-count-regular = 常規
folder-count-tag = 搭檔
folder-count-run = MB
folder-count-slot-in = 插入
build-chip-unknown = 晶片#{ $id }
build-patch-card-unknown = 改造卡#{ $id }
build-navicust-part-unknown = NaviCust零件#{ $id }
build-violation-navicust-materialization = 實體化的NaviCust網格與已安裝零件不符。
build-violation-chip-illegal-for-program-deck = 此卡槽不能使用該程式晶片。
build-violation-program-deck-exceeds-memory = 連線卡組占用{ $used }MB；容量為{ $limit }MB。
build-violation-slot-in-chip-exceeds-memory = 此SLOT IN晶片占用{ $used }MB；上限為{ $limit }MB。
build-violation-program-deck-missing-navi = 程式卡組沒有有效的領航員晶片。
build-violation = { $subject }：{ $reason }
build-violation-patch-cards-exceed-memory = 改造卡總記憶體：{ $used }MB；上限為{ $limit }MB。
build-violation-patch-card4-wrong-slot-reason = 安裝在改造卡槽{ $actual_slot }；應位於{ $expected_slot }。
build-violation-patch-card4-not-in-catalog-reason = 改造卡槽{ $actual_slot }不在此遊戲的目錄中。
build-violation-folder-not-full = 卡組中有 { $used } 張晶片，需要 { $required } 張。
build-violation-chip-illegal-for-game = 此發行版中沒有。
build-violation-chip-other-version = 來自{ $other }；在{ $version }中不可用。
build-violation-chip-code-unavailable = 此代碼不適用於該晶片。
build-violation-too-many-copies-of-chip = 已安裝 { $used } 張；上限為 { $limit } 張。
build-violation-too-many-navi-chips = 卡組中有 { $used } 張領航員晶片；上限為 { $limit } 張。
build-violation-too-many-mega-chips = 卡組中有 { $used } 張MEGA晶片；上限為 { $limit } 張。
build-violation-too-many-giga-chips = 卡組中有 { $used } 張GIGA晶片；上限為 { $limit } 張。
build-violation-too-many-dark-chips = 卡組中有 { $used } 張黑暗晶片；上限為 { $limit } 張。
build-violation-regular-chip-exceeds-memory = 常規晶片占用 { $used }MB；上限為 { $limit }MB。
build-violation-tag-chips-exceed-memory = 搭檔晶片共占用 { $used }MB；上限為 { $limit }MB。
build-violation-navicust-invalid-shape-reason = 以無效形狀放置在網格中。
save-edit-sort = 排序
save-edit-clear = 全部清除
folder-sort-id = ID
folder-sort-name = 名稱
folder-sort-code = 代碼
folder-sort-attack = 攻擊力
folder-sort-ap = AP
folder-sort-element = 屬性
folder-sort-mb = MB
folder-sort-hp = HP
folder-sort-sp = SP
navi-base-hp = HP
navi-buster-attack = 攻擊
navi-buster-rapid = 連射
navi-buster-charge = 蓄力
navicust-edit-grid = 領航客製
navicust-edit-rotate = 旋轉
navicust-edit-compress = 壓縮
navicust-edit-uncompress = 解壓縮
navicust-board = 方格
navicust-command-line = 命令列
navicust-plus-part = 加成零件
navicust-out-of-bounds = 超出範圍
navicust-color = 選擇顏色
navicust-size = 大小
navicust-in-hand = 移動中
navicust-put-away = 收回
navicust-click-to-put-away = 點擊以收回
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = 名稱
patch-card-sort-mb = MB
patch-card4-none = 無
mod-card-max-hp = HP+{ $amount }
mod-card-buster-attack = 子彈攻擊力{ $level }
mod-card-b-button = B鍵：{ $shot }
mod-card-b-charge = 集氣射擊：{ $shot }
mod-card-b-left = B+←：{ $shot }
mod-card-custom = 改裝+{ $amount }
mod-card-mega-folder = MEGA資料+{ $amount }
mod-card-giga-folder = GIGA資料+{ $amount }
mod-card-triple-supporter = 萊西・比特・探戈
mod-card-full-synchro = 開場完全同步
mod-card-all-guard = 全部防禦
mod-card-panel-step = { $panel ->
    [broken] 地面轉換：洞穴
    [cracked] 地面轉換：裂痕
    [metal] 地面轉換：金屬
   *[holy] 地面轉換：神聖
}
mod-card-aura = { $aura ->
    [barrier-100] 開場防護罩100
    [barrier-200] 開場防護罩200
   *[life-aura] 開場生命靈光
}
mod-card-soul = { $soul ->
    [roll] 以蘿露之魂開始
    [guts] 以氣力之魂開始
    [wind] 以風之魂開始
    [search] 以偵察之魂開始
    [fire] 以火焰之魂開始
    [thunder] 以閃電之魂開始
    [proto] 以布魯斯之魂開始
    [number] 以數字之魂開始
    [metal] 以金屬之魂開始
    [junk] 以廢鐵之魂開始
    [aqua] 以水之魂開始
   *[wood] 以木之魂開始
}
mod-card-color = { $color ->
    [red] 洛克人顏色：紅色
    [yellow] 洛克人顏色：黃色
    [white] 洛克人顏色：白色
   *[green] 洛克人顏色：綠色
}
mod-card-pet-menu = { $color ->
    [blue] PET畫面顏色：藍色
    [pink] PET畫面顏色：粉紅色
    [green] PET畫面顏色：綠色
   *[black] PET畫面顏色：黑色
}
mod-card-shot = { $shot ->
    [zap-ring] 電磁環
    [water-gun] 泡沫散彈
    [flower] 挑釁
    [reflect] 反射
    [guts-machine-gun] 氣力機槍
    [trap] 反晶片
    [cracked-panel] 裂縫子彈
    [poison-panel] 毒氣子彈
    [grass-panel] 草地子彈
   *[ice-panel] 冰凍子彈
}
mod-card-bug = { $bug ->
    [confused] 邊界移動BUG+1
    [auto-move] 邊界移動BUG+2
    [hp] 戰鬥HP BUG+{ $amount }
    [custom-hp] 改裝HP BUG+1
    [custom-less] 改裝HP BUG+2
   *[poison-step] 地面BUG+3
}
auto-battle-data-secondary-standard-chips = 標準晶片（副）
auto-battle-data-standard-chips = 標準晶片
auto-battle-data-mega-chips = MEGA 晶片
auto-battle-data-giga-chip = GIGA 晶片
auto-battle-data-combos = 連段
auto-battle-data-program-advance = 程式進階
auto-battle-data-edit-used = 已使用
auto-battle-data-edit-secondary = 副
save-tab-program-deck = 程式卡組
save-tab-party = 隊伍
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = 插入 { $max }MB
party-partners = 夥伴
party-in-party = 已在隊伍中
party-free = 空閒
party-needs-slots = 需要 { $count } 個插槽
bn5ds-leader = 隊長
bn5ds-team-none = (無)
bn5ds-chip-attack = 晶片
bn5ds-partycust-empty = 沒有程式
build-violation-partycust-gauge = 自訂量表已使用 {$used}/{$limit} 格。
build-violation-partycust-gauge-with-program = 此程式占用{ $cost }格；總計{ $used }格；上限為{ $limit }格。
build-violation-partycust-copies = 已裝備 {$used} 次；上限為 {$limit} 次。
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = 選擇遊戲
play-saves-count = { $count } 個存檔
play-no-rom = 找不到 ROM
play-patch = 補丁
play-version = 版本
play-solo = 單人遊玩
save-error-empty = 請輸入名稱。
save-error-invalid = 無法使用此名稱。
save-error-exists = 已有同名存檔。
save-error-failed = 操作失敗：{ $error }
hint-move = 移動
hint-choose = 選擇
hint-back = 返回
hint-close = 關閉
hint-cancel = 取消
hint-game = 選擇遊戲
hint-tab = 切換分頁
hint-copy = 複製
session-resume = 繼續
session-quit = 離開遊戲
session-failed = 遊戲無法啟動
session-failed-close = 確定
hint-menu = 選單
replay-seek = 跳轉
replay-controls = 控制
replay-key-space = 空白鍵
replay-stop = 停止觀看
replay-missing-rom = 收藏庫中缺少所需的遊戲。
hint-setting = 變更設定
lobby-is-ready = 已準備
lobby-not-ready = 未準備
lobby-code-label = 連線碼
lobby-send-code = 把它傳給對手。
lobby-copy = 複製
lobby-copied = 已複製
lobby-match = 對戰
lobby-link = 連線
lobby-not-connected = 未連線
lobby-on = 開
lobby-off = 關
hint-drop = 放下
hint-place = 放置
hint-replace = 替換
hint-regular = 常規
hint-tag = 標籤
hint-reorder = 移動
hint-remove = 移除
hint-pick-up = 拿起
hint-put-in = 放入
hint-take = 拿取
hint-add = 新增
edit-navi = 領航員
edit-search = 搜尋…
edit-card-installed = 已安裝
edit-card-needs = 需要 { $mb }MB
edit-library = 晶片庫
edit-cards = 卡片
edit-not-legal = 此配置違反了遊戲規則。
edit-other-versions = 顯示其他版本的晶片
edit-cant-save = 無法儲存：{ $problem }
edit-save-anyway-title = 此配置違反了遊戲規則。仍要儲存嗎？
edit-save-anyway-body = 對戰中，對手會收到你的配置無效的提示，並可查看原因。
edit-save-anyway = 仍然儲存
edit-no-regular = 此遊戲沒有常規晶片。
edit-no-tag = 此遊戲沒有標籤晶片。
edit-tag-not-regular = 標籤晶片不能作為常規晶片。
edit-regular-not-tag = 常規晶片不能作為標籤晶片。
edit-navicust-full = NaviCust 已滿。
edit-folder-full = 卡組已滿。
edit-add-chips = 新增晶片
edit-no-chips-found = 沒有找到晶片。
edit-no-cards-found = 沒有找到卡片。
edit-no-programs-found = 沒有找到程式。
edit-all = 全部
edit-part-doesnt-fit = 放不下。
edit-not-saved = 存檔未寫入：{ $error }
edit-discard-title = 放棄變更？
edit-discard = 放棄
edit-keep-editing = 繼續編輯
hint-switch = 開/關
hint-count = 次數
hint-type-count = 輸入次數
hint-zero = 歸零
edit-slot = 槽位
edit-effects = 效果
edit-bugs = BUG
edit-slots = 插槽
edit-empty = 空
edit-up = 上
edit-down = 下
edit-cost = 消耗
edit-programs = 程式
edit-solid-parts = 實心零件
edit-plus-parts = 加成零件
edit-file = 檔案
edit-armor = 裝甲
edit-style = 形態
edit-style-off-color = 異色零件過多
edit-ex-code = EX代碼
edit-ex-code-none = 無
edit-part-copies = 同一程式的其他零件以這種壓縮狀態放不下。
navicust-bug = { $bug ->
    [movement] 移動BUG
    [hp] 戰鬥HP BUG
    [custom-hp] 改裝HP BUG
    [panel] 地面BUG
    [buster] 強化槍BUG
    [shot] B鍵射擊BUG
    [gauge] 改裝槽變慢
    [encounters] 遇敵增加
    [support] 無支援領航員
    [result] 只掉金錢
    [auto-chips] 晶片自動使用
    [poison-step] 走過留下毒地面
    [half-hp] HP減半
   *[custom] 改裝−{ $amount }
}
replays-chart-none = 此重播沒有 HP 圖表。
link-connection = 連線
link-jitter = 抖動
link-seat = 席位
link-round-trip = 往返
link-rollback = 回滾深度
link-speed = 速度
