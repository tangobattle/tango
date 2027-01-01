# Everything Tango says, in this language.

# Window
# Endonym for this locale; shown in the language picker.
LANGUAGE = 日本語
window-title = Tango
# Tooltip on the top bar's close button (fullscreen only).
window-quit = Tango を終了
# Crash handler dialogs (parent process)
crash = Tango がエラーで終了しました。

    報告の際は次のログファイルを添付してください：

    { $path }
crash-no-log = Tango がエラーで終了しました。

    { $error }
# Discord rich presence
discord-presence-looking = 募集中
discord-presence-in-single-player = 一人用モード中
discord-presence-in-lobby = ロビー待機中
discord-presence-in-progress = 対戦中
# Top-bar tabs
tab-play = 対戦
tab-replays = リプレイ
tab-patches = パッチ
tab-settings = 設定
# Play selectors
play-no-game = ゲーム未選択
save-actions = セーブデータの操作
# Save management
save-open-folder = フォルダを開く
save-duplicate = 複製
save-rename = 名前変更
save-delete = 削除
save-rename-confirm = 名前変更
save-delete-confirm = 削除
save-action-cancel = キャンセル
save-delete-prompt = { $name } を削除しますか？
save-name-placeholder = 新しい名前
save-new = 新規セーブ
save-new-confirm = 作成
save-template-default = （デフォルト）
empty-scanning-title = ライブラリをスキャンしています…
empty-scanning-body = ROM・セーブ・パッチを読み込んでいます。
# Empty-state hints
empty-no-roms-title = ROMが見つかりません
empty-no-roms-body = バトルネットワーク／ロックマンエグゼの .gba ファイルを次の場所に置いてください：
empty-no-saves-title = このゲームのセーブがありません
empty-no-saves-body = このゲームの .sav ファイルを次の場所に置いてください：
empty-no-saves-body-web = このゲームの .sav を追加してください。
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = 失敗
play-no-patch = パッチなし
play-version-placeholder = —
# Play bottom strip
play-link-code = リンクコード（空欄でランダム生成）
play-training = トレーニング
training-opponent-view = 相手画面の表示
opponent-view-off = オフ
opponent-view-picture-in-picture = ピクチャーインピクチャー
opponent-view-stack-horizontally = 横に並べる
opponent-view-stack-vertically = 縦に並べる
training-swap = 左右を入れ替える
play-fight = 対戦
play-cancel = キャンセル
play-status-connecting = マッチメイキングサーバーに接続中…
play-status-direct-connecting = 対戦相手に接続中…
play-status-waiting-opponent = 対戦相手を待っています…
play-status-negotiating = ネゴシエーション中…
play-status-failed = 接続失敗
play-status-signaling-version-too-old = このバージョンのTangoはオンライン対戦には古すぎます。Tangoを更新してください。
play-status-signaling-version-too-new = マッチメイキングサーバーがこのバージョンのTangoに対応していません。
play-status-signaling-rejected = マッチメイキングサーバーに接続を拒否されました: { $reason }
play-status-signaling-unreachable = マッチメイキングサーバーに接続できませんでした: { $error }
play-status-signaling-failed = マッチメイキングに失敗しました: { $error }
play-status-peer-connection-failed = 相手に接続できませんでした: { $error }
play-status-negotiate-expected-hello = 相手から想定したハンドシェイクが届きませんでした。
play-status-negotiate-version-too-old = 相手は古いバージョンのTangoを使用しています。
play-status-negotiate-version-too-new = 相手は新しいバージョンのTangoを使用しています。
play-status-negotiate-failed = ネゴシエーション中にエラーが発生しました: { $error }
lobby-waiting = 待機中…
lobby-no-game = （ゲーム未選択）
lobby-latency = Ping: { $ms } ms
lobby-latency-direct = Ping（直接）: { $ms } ms
lobby-latency-relayed = Ping（中継）: { $ms } ms
lobby-direct-host = UDP ポート { $port } でホスト中
lobby-direct-connect = UDP で { $target } に接続中
lobby-handshake = 設定交換中…
lobby-match-type = マッチタイプ
lobby-frame-delay-suggest = Pingから推奨
lobby-no-match-types = （このゲームには対戦モードがありません）
lobby-pick-game-first = まずゲームを選んでください
lobby-compat-ok = 互換あり — 対戦できます。
lobby-compat-missing-game = ゲームが選択されていない側があります。
lobby-compat-missing-rom = どちらかにゲームまたはパッチがインストールされていません。
lobby-compat-fetching-patch = この対戦のパッチをダウンロードしています…
lobby-compat-fetching-patch-progress = この対戦のパッチをダウンロードしています… { $percent }%
lobby-compat-patch-failed = この対戦のパッチをダウンロードできませんでした
lobby-compat-version-mismatch = ゲームのバージョンが一致しません（パッチ／ROM が異なる）。
lobby-compat-sim-too-old = このゲームのネットプレイは相手のTangoのバージョン以降に変更されました — 相手の更新が必要です。
lobby-compat-sim-too-new = このゲームのネットプレイはあなたのTangoのバージョン以降に変更されました — 更新が必要です。
lobby-compat-match-mismatch = 対戦モードが一致しません。
lobby-game-mismatch = ゲームが一致しません
lobby-game-mismatch-theirs = 相手のゲームは { $game } です。
lobby-ready = 準備完了
lobby-unready = 取消
lobby-match-starting = 開始中…
lobby-blind-mine = 構築を隠す
lobby-blind-peer-on = 相手は構築を隠しています。
lobby-blind-self-on = 自分の構築を隠しています。
session-opponent = 相手の構築
session-self = 自分の構築
session-dock-self = 自分の構築を横に固定
session-dock-opponent = 相手の構築を横に固定
session-build-warning-title = 相手の構築が無効です
session-build-warning-show-violations = 違反内容を表示
session-build-warning-hide-violations = 違反内容を隠す
session-stat-skew = ずれ
# Reconnect / data folder / save-view tabs
session-stat-lead = リード
session-results-victory = 勝利！
session-results-defeat = 敗北
session-results-draw = 引き分け
session-results-no-contest = 対戦終了
session-results-disconnected = 相手の接続が切断されました
session-results-no-rounds = ラウンドの決着がつく前に対戦が終了しました。
session-results-vs = vs { $nickname }
session-results-you = あなた
session-results-round = ラウンド{ $number }
session-results-draws = { $count }ラウンドが引き分けに終わりました
session-results-watch-replay = リプレイを再生
session-results-done = 完了
# Folder pane
save-copy = コピー
copied = コピーしました！
# Common
save-empty = このセーブにはこのビューのデータがありません。
# Replays
replays-filter-all-games = すべて
replays-filter-any-time = すべての期間
replays-filter-past-day = 過去24時間
replays-filter-past-week = 過去1週間
replays-filter-past-month = 過去1か月
replays-filter-past-year = 過去1年
replays-filter-search-placeholder = リプレイを検索…
replays-analyzing = リプレイを解析中…
replays-show-incomplete = 未完了も表示
replays-direct-marker = （ダイレクト）
replays-watch = 再生
replays-export = 録画
replays-export-progress = 録画中…
replays-export-cancel = キャンセル
replays-export-cancelling = キャンセル中…
replays-export-success = 録画が完了しました。
replays-export-error = 録画に失敗しました: { $error }
replays-export-no-ffmpeg = ffmpeg が必要です。インストールしてからもう一度お試しください。
replays-export-no-rounds = 書き出すラウンドが選択されていません
replays-export-open = 動画を開く
replays-export-scale = 拡大率
replays-export-scale-raw = RAW
replays-export-twosided = 両面表示
replays-export-rounds = ラウンド:
replays-export-setup = 準備
replays-export-rounds-analyzing = ラウンド: 対戦を解析中…
replays-export-save-as = 名前を付けて保存…
playback-close = 閉じる
playback-play = 再生
playback-pause = 一時停止
playback-next-frame = コマ送り
playback-speed = 速度
playback-speed-custom-screen = どちらかのカスタム画面中は2倍速
playback-input-display = 入力表示 (I)
playback-clip-start = クリップの開始位置を設定
playback-clip-end = クリップの終了位置を設定
playback-clip-clear = クリップ範囲をクリア
playback-clip-export = クリップを書き出す
playback-disconnect = 切断
playback-disconnect-prompt = この試合から切断しますか？
playback-disconnect-detail = 相手との試合を終了します。
playback-cancel = キャンセル
playback-reconnecting = 接続が切れました
playback-reconnecting-detail = 再接続中…
playback-priming-match = 試合を開始中…
playback-priming-match-detail = 両方のゲームをバトルまで起動しています。
playback-priming-peer = 相手を待っています…
playback-priming-peer-detail = 相手のゲームはまだ起動中です。
playback-priming-replay = リプレイを開始中…
playback-priming-replay-detail = ゲームをバトルまで起動しています。
playback-priming-elapsed = { $secs }秒
replays-select-prompt = リプレイを選択してください。
replays-streamer-hidden = HPとチップの履歴は配信モードでは非表示です。
replays-streamer-show = 表示
replays-queue-add = キューに追加
replays-queue-count = { $n }件キュー中
replays-queue-play = キューを再生
replays-queue-clear = キューを空にする
replays-queue-missing = リプレイファイルがありません
replays-queue-up-next = 次に{ $n }件
playback-queue-autoplay = キューの次を自動再生
replays-scanning = リプレイをスキャンしています…
play-opponent = 相手
replays-round-count = { $count }ラウンド
replays-incomplete = 未完了
play-you = 自分
patches-refresh = 更新
patches-refreshing = 更新中…
patches-refresh-failed = 更新に失敗しました: { $error }
patches-install = インストール
patches-uninstall = 削除
patches-installed = インストール済み
patches-cancel = ダウンロードをキャンセル
replays-patch-downloading = このリプレイのパッチをダウンロードしています…
replays-patch-downloading-progress = このリプレイのパッチをダウンロードしています… { $percent }%
replays-patch-download-failed = このリプレイのパッチをダウンロードできませんでした
replays-watch-in-lobby = リプレイを見るにはロビーを退出してください。
patches-downloading = ダウンロード中…
patches-downloading-progress = ダウンロード中… { $percent }%
patches-download-failed = ダウンロードに失敗しました
patches-retry = 再試行
patches-reveal-package = パッケージを表示
patches-open-folder = フォルダを開く
patches-favorite = お気に入り
patches-unfavorite = お気に入り解除
patches-search-placeholder = パッチを検索…
patches-filter-all = すべて
patches-filter-installed = インストール済み
patches-filter-available = 利用可能
patches-select-prompt = パッチを選択してください。
patches-scanning = パッチをスキャンしています…
patches-readme-placeholder = このパッチにはREADMEがありません。
patches-details-authors = 作者:
patches-details-license = ライセンス:
patches-details-source = ソース:
patches-details-games = 対応ゲーム:
patches-netplay-compatibility = ネットプレイ互換性:
patches-netplay-isolated = このバージョンのみ
patches-netplay-vanilla = 未パッチのゲームと対戦可能
patches-netplay-group = 対戦可能: { $group }
# Settings panel
settings-section-general = 一般
settings-section-graphics = グラフィック
settings-section-netplay = ネットプレイ
settings-section-audio = オーディオ
settings-volume = 音量
settings-nickname = ニックネーム
settings-language = 言語
settings-streamer-mode = 配信モード
settings-section-about = アプリ情報
settings-about-made-with = 使用ソフトウェア
settings-about-show = クレジットとライセンス
about-credits = クレジット
about-credits-note = Tango の制作者
about-font = フォント
about-no-license = ライセンスの記載なし
about-no-license-file = このパッケージにはライセンスファイルが含まれていません。ライセンスは上に記載のとおりです。
settings-section-input = 操作
settings-input-press-key = キーを押してください
settings-input-press-button = ボタンを押してください
settings-input-add-key = キーを追加
settings-input-add-button = ボタンを追加
settings-input-remove = { $input } を外す
settings-input-reset = 初期設定に戻す
settings-input-keyboard = キーボード
settings-input-controller = コントローラー
input-key-move = 移動
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = スタート
input-key-select = セレクト
input-key-mic = マイクに息をふきかける
input-key-speed-up = 早送り
input-key-setups = 構築を表示
input-gamepad-south = 下ボタン
input-gamepad-east = 右ボタン
input-gamepad-west = 左ボタン
input-gamepad-north = 上ボタン
input-gamepad-dpad = 十字キー{ $arrow }
input-gamepad-left-stick = Lスティック{ $arrow }
input-gamepad-right-stick = Rスティック{ $arrow }
input-gamepad-touchpad = タッチパッド
settings-theme = テーマ
settings-theme-dark = ダーク
settings-theme-light = ライト
settings-accent = アクセントカラー
settings-accent-tango-green = タンゴグリーン
settings-accent-megaman-blue = ロックマンブルー
settings-accent-protoman-red = ブルースレッド
settings-accent-roll-pink = ロールピンク
settings-accent-gutsman-yellow = ガッツマンイエロー
settings-accent-bass-purple = フォルテパープル
settings-group-patches = パッチ
settings-matchmaking-endpoint = マッチメイキングエンドポイント
settings-data-folder = データフォルダ
settings-data-folder-change = 変更…
settings-files = ファイル
files-add = ファイルを追加…
files-download = ダウンロード
files-added = 追加しました。ROM：{ $roms } · セーブ：{ $saves } · リプレイ：{ $replays }
files-unknown = ROM・セーブ・リプレイ以外のファイル：{ $count }
welcome-step-roms-description-web = ロックマンエグゼ／Battle Network の ROM（.gba、.nds）を選んでください。このブラウザに保存されます。
welcome-step-roms-description-mobile = ロックマンエグゼ／Battle Network の ROM（.gba、.nds）を選んでください。Tango がそれぞれのコピーを保存します。
settings-patch-repo = パッチリポジトリ
settings-enable-patch-autoupdate = パッチを自動更新する
settings-allow-prerelease-upgrades = プレリリースも対象にする
settings-netplay-frame-delay = フレーム遅延
settings-use-relay = リレーサーバーを使用
settings-use-relay-auto = 自動
settings-use-relay-always = 常に使用
settings-use-relay-never = 使用しない
settings-window-size = ウィンドウサイズ
settings-fullscreen = フルスクリーン
settings-video-filter = ビデオフィルター
settings-ui-scale = UI拡大率
settings-fractional-scaling = フラクショナルスケーリング
settings-ds-screen-stacking = 画面の配置
settings-ds-screen-stacking-horizontal = 横並び
settings-ds-screen-stacking-vertical = 縦並び
settings-ds-screen-stacking-primary-only = メイン画面のみ
settings-ds-primary-screen = メイン画面
settings-ds-primary-screen-upper = 上画面
settings-ds-primary-screen-touch = タッチ画面
settings-hide-emulator-border = エミュレーターの枠を非表示
updater-latest-version = 最新バージョン: { $version }
updater-checking = 更新を確認中…
updater-available = Tango v{ $version } が利用可能です。
updater-update-now = 今すぐ更新
updater-not-now = 後で
updater-up-to-date = v{ $version } (最新)
updater-updating = Tango v{ $version } に更新中…
updater-failed = Tango v{ $version } に更新できませんでした。
# Welcome screen
welcome-title = Tango へようこそ！
welcome-subtitle = 対戦できる前にいくつかの初期設定をしてください。
welcome-continue = 続ける
welcome-step-roms = ROM を追加
welcome-step-roms-description = ロックマンエグゼ／Battle Network の .gba ファイルを次の場所に置いてください：
welcome-step-roms-detected = { $count } 個の ROM を検出しました。
welcome-step-nickname = ニックネームを設定
welcome-step-nickname-description = 設定からいつでも変更できます。
welcome-open-folder = ROM フォルダを開く
welcome-roms-needed = 続行するには ROM を 1 つ以上追加してください。
# Common actions
rescan = 再スキャン
save-review = 確認
save-tab-navicust = ナビカス
save-tab-folder = フォルダ
save-tab-patch-cards = パッチカード
save-tab-auto-battle-data = オートバトルデータ
save-file = ファイル{ $num }
folder-group = チップでまとめる
folder-group-short = まとめる
save-copy-image = 画像をコピー
save-edit = 編集
save-edit-save = 保存
save-edit-cancel = キャンセル
folder-edit-folder = フォルダ
folder-class-standard = スタンダード
folder-count-chips = チップ
folder-count-navi = ナビ
folder-count-mega = メガ
folder-count-giga = ギガ
folder-count-dark = ダーク
folder-count-regular = レギュラー
folder-count-tag = タッグ
folder-count-run = MB
folder-count-slot-in = スロットイン
build-chip-unknown = チップ#{ $id }
build-patch-card-unknown = パッチカード#{ $id }
build-navicust-part-unknown = ナビカスパーツ#{ $id }
build-violation-navicust-materialization = 展開済みナビカスグリッドが装備パーツと一致しません。
build-violation-chip-illegal-for-program-deck = このデッキスロットでは使用できないプログラムチップです。
build-violation-program-deck-exceeds-memory = 配線デッキは{ $used }MB使用しています。容量は{ $limit }MBです。
build-violation-slot-in-chip-exceeds-memory = このSLOT INチップは{ $used }MB使用しています。上限は{ $limit }MBです。
build-violation-program-deck-missing-navi = プログラムデッキに有効なナビチップがありません。
build-violation = { $subject }：{ $reason }
build-violation-patch-cards-exceed-memory = 改造カードの合計容量は{ $used }MBです。上限は{ $limit }MBです。
build-violation-patch-card4-wrong-slot-reason = 改造カードスロット{ $actual_slot }に登録されています。正しいスロットは{ $expected_slot }です。
build-violation-patch-card4-not-in-catalog-reason = 改造カードスロット{ $actual_slot }は、このゲームのカタログにありません。
build-violation-folder-not-full = フォルダには必要な{ $required }枚のうち{ $used }枚のチップが入っています。
build-violation-chip-illegal-for-game = この版のゲームには収録されていません。
build-violation-chip-other-version = { $other }のチップです。{ $version }では使用できません。
build-violation-chip-code-unavailable = このコードはこのチップでは使用できません。
build-violation-too-many-copies-of-chip = { $used }枚入っています。上限は{ $limit }枚です。
build-violation-too-many-navi-chips = フォルダにナビチップが{ $used }枚入っています。上限は{ $limit }枚です。
build-violation-too-many-mega-chips = フォルダにメガチップが{ $used }枚入っています。上限は{ $limit }枚です。
build-violation-too-many-giga-chips = フォルダにギガチップが{ $used }枚入っています。上限は{ $limit }枚です。
build-violation-too-many-dark-chips = フォルダにダークチップが{ $used }枚入っています。上限は{ $limit }枚です。
build-violation-regular-chip-exceeds-memory = レギュラーチップは{ $used }MB使用しています。上限は{ $limit }MBです。
build-violation-tag-chips-exceed-memory = タッグチップは{ $used }MB使用しています。上限は{ $limit }MBです。
build-violation-navicust-invalid-shape-reason = 不正な形状でグリッド上に配置されています。
save-edit-sort = 並べ替え
save-edit-clear = すべてクリア
folder-sort-id = ID
folder-sort-name = 名前
folder-sort-code = コード
folder-sort-attack = 攻撃力
folder-sort-ap = AP
folder-sort-element = 属性
folder-sort-mb = MB
folder-sort-hp = HP
folder-sort-sp = SP
navi-base-hp = HP
navi-buster-attack = アタック
navi-buster-rapid = ラピッド
navi-buster-charge = チャージ
navicust-edit-grid = ナビカスタマイザー
navicust-edit-rotate = 回転
navicust-edit-compress = 圧縮
navicust-edit-uncompress = 解凍
navicust-board = ボード
navicust-command-line = コマンドライン
navicust-plus-part = プラスパーツ
navicust-out-of-bounds = はみ出し
navicust-color = カラー選択
navicust-size = サイズ
navicust-in-hand = 移動中
navicust-put-away = しまう
navicust-click-to-put-away = クリックでしまう
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = 名前
patch-card-sort-mb = MB
patch-card4-none = なし
mod-card-max-hp = HP+{ $amount }
mod-card-buster-attack = バスター攻撃力{ $level }
mod-card-b-button = Bボタン:{ $shot }
mod-card-b-charge = チャージショット:{ $shot }
mod-card-b-left = B+←:{ $shot }
mod-card-custom = カスタム+{ $amount }
mod-card-mega-folder = メガフォルダ+{ $amount }
mod-card-giga-folder = ギガフォルダ+{ $amount }
mod-card-triple-supporter = ラッシュ・ビート・タンゴ
mod-card-full-synchro = 最初からフルシンクロ
mod-card-all-guard = オールガード
mod-card-panel-step = { $panel ->
    [broken] パネルチェンジ:アナ
    [cracked] パネルチェンジ:ヒビ
    [metal] パネルチェンジ:メタル
   *[holy] パネルチェンジ:ホーリー
}
mod-card-aura = { $aura ->
    [barrier-100] 最初からバリア100
    [barrier-200] 最初からバリア200
   *[life-aura] 最初からライフオーラ
}
mod-card-soul = { $soul ->
    [roll] ロールソウルで開始
    [guts] ガッツソウルで開始
    [wind] ウインドソウルで開始
    [search] サーチソウルで開始
    [fire] ファイアソウルで開始
    [thunder] サンダーソウルで開始
    [proto] ブルースソウルで開始
    [number] ナンバーソウルで開始
    [metal] メタルソウルで開始
    [junk] ジャンクソウルで開始
    [aqua] アクアソウルで開始
   *[wood] ウッドソウルで開始
}
mod-card-color = { $color ->
    [red] ロックマンカラー:レッド
    [yellow] ロックマンカラー:イエロー
    [white] ロックマンカラー:ホワイト
   *[green] ロックマンカラー:グリーン
}
mod-card-pet-menu = { $color ->
    [blue] PET画面カラー:ブルー
    [pink] PET画面カラー:ピンク
    [green] PET画面カラー:グリーン
   *[black] PET画面カラー:ブラック
}
mod-card-shot = { $shot ->
    [zap-ring] ザップリング
    [water-gun] バブルショット
    [flower] ちょうはつ
    [reflect] リフレクト
    [guts-machine-gun] マシンガン
    [trap] アンチチップ
    [cracked-panel] クラックバスター
    [poison-panel] ポイズンバスター
    [grass-panel] グラスバスター
   *[ice-panel] アイスバスター
}
mod-card-bug = { $bug ->
    [confused] いどうバグ+1
    [auto-move] いどうバグ+2
    [hp] バトルHPバグ+{ $amount }
    [custom-hp] カスタムHPバグ+1
    [custom-less] カスタムHPバグ+2
   *[poison-step] パネルバグ+3
}
auto-battle-data-secondary-standard-chips = スタンダードチップ（補助）
auto-battle-data-standard-chips = スタンダードチップ
auto-battle-data-mega-chips = メガチップ
auto-battle-data-giga-chip = ギガチップ
auto-battle-data-combos = コンボ
auto-battle-data-program-advance = プログラムアドバンス
auto-battle-data-edit-used = 使用回数
auto-battle-data-edit-secondary = 補助
save-tab-program-deck = プログラムデッキ
save-tab-party = パーティー
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = スロットイン { $max }MB
party-partners = パートナー
party-in-party = パーティにいます
party-free = 空き
party-needs-slots = { $count }スロット必要
bn5ds-leader = リーダー
bn5ds-team-none = (なし)
bn5ds-chip-attack = チップ
bn5ds-partycust-empty = プログラムなし
build-violation-partycust-gauge = カスタマイザーのゲージが{$used}/{$limit}ブロック使用されています。
build-violation-partycust-gauge-with-program = このプログラムは{ $cost }ブロック使用します。合計は{ $used }、上限は{ $limit }です。
build-violation-partycust-copies = {$used}個装備されています。上限は{$limit}個です。
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = ゲームを選択
play-saves-count = セーブ { $count } 件
play-no-rom = ROMが見つかりません
play-patch = パッチ
play-version = バージョン
play-solo = ひとりで遊ぶ
save-error-empty = 名前を入力してください。
save-error-invalid = この名前は使えません。
save-error-exists = 同じ名前のセーブがすでにあります。
save-error-failed = 失敗しました：{ $error }
hint-move = 移動
hint-choose = 決定
hint-back = 戻る
hint-close = 閉じる
hint-cancel = キャンセル
hint-game = ゲームを選択
hint-tab = タブ切り替え
hint-copy = コピー
session-resume = 再開
session-quit = ゲームを終了
session-failed = ゲームを開始できませんでした
session-failed-close = OK
hint-menu = メニュー
replay-seek = シーク
replay-controls = 操作
replay-key-space = Space
replay-stop = 再生をやめる
replay-missing-rom = 必要なゲームがライブラリにありません。
hint-setting = 設定を変更
lobby-is-ready = 準備完了
lobby-not-ready = 準備中
lobby-code-label = リンクコード
lobby-send-code = 対戦相手に送ってください。
lobby-copy = コピー
lobby-copied = コピーしました
lobby-match = 対戦
lobby-link = 接続
lobby-not-connected = 未接続
lobby-on = オン
lobby-off = オフ
hint-drop = 置く
hint-place = 配置
hint-replace = 入れ替え
hint-regular = レギュラー
hint-tag = タッグ
hint-reorder = 並べ替え
hint-remove = 外す
hint-pick-up = 持ち上げる
hint-put-in = 入れる
hint-take = 取る
hint-add = 追加
edit-navi = ナビ
edit-search = 検索…
edit-card-installed = 装備中
edit-card-needs = { $mb }MB必要
edit-library = ライブラリ
edit-cards = カード
edit-not-legal = このビルドはゲームのルールに反しています。
edit-other-versions = 他バージョンのチップを表示
edit-cant-save = 保存できません：{ $problem }
edit-save-anyway-title = このビルドはゲームのルールに反しています。それでも保存しますか？
edit-save-anyway-body = 対戦では、あなたの構築が無効であることが相手に通知され、理由も表示されます。
edit-save-anyway = それでも保存
edit-no-regular = このゲームにはレギュラーチップがありません。
edit-no-tag = このゲームにはタッグチップがありません。
edit-tag-not-regular = タッグチップはレギュラーにできません。
edit-regular-not-tag = レギュラーチップはタッグにできません。
edit-navicust-full = ナビカスがいっぱいです。
edit-folder-full = フォルダがいっぱいです。
edit-add-chips = チップを追加
edit-no-chips-found = チップが見つかりません。
edit-no-cards-found = カードが見つかりません。
edit-no-programs-found = プログラムが見つかりません。
edit-all = すべて
edit-part-doesnt-fit = そこには置けません。
edit-not-saved = セーブを書き込めませんでした：{ $error }
edit-discard-title = 変更を破棄しますか？
edit-discard = 破棄する
edit-keep-editing = 編集を続ける
hint-switch = オン/オフ
hint-count = 回数
hint-type-count = 回数を入力
hint-zero = ゼロ
edit-slot = スロット
edit-effects = 効果
edit-bugs = バグ
edit-slots = スロット
edit-empty = 空き
edit-up = 上
edit-down = 下
edit-cost = コスト
edit-programs = プログラム
edit-solid-parts = ソリッドパーツ
edit-plus-parts = プラスパーツ
edit-file = ファイル
edit-armor = アーマー
edit-style = スタイル
edit-style-off-color = 色ちがいのパーツが多すぎます
edit-ex-code = EXコード
edit-ex-code-none = なし
edit-part-copies = 同じパーツのほかの分が、この圧縮状態では入りません。
navicust-bug = { $bug ->
    [movement] いどうバグ
    [hp] バトルHPバグ
    [custom-hp] カスタムHPバグ
    [panel] パネルバグ
    [buster] バスターバグ
    [shot] Bボタンショットバグ
    [gauge] カスタムゲージ低速
    [encounters] エンカウント増加
    [support] サポートナビなし
    [result] ゼニーのみ
    [auto-chips] チップ自動使用
    [poison-step] 歩くと毒パネル
    [half-hp] HP半減
   *[custom] カスタム−{ $amount }
}
replays-chart-none = このリプレイのHPグラフはありません。
link-connection = 接続
link-jitter = ジッター
link-seat = 席
link-round-trip = 往復
link-rollback = 巻き戻し
link-speed = 速度
