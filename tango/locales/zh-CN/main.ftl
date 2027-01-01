# Everything Tango says, in this language.

# Window
# Endonym for this locale; shown in the language picker.
LANGUAGE = 简体中文（中国）
window-title = Tango
# Tooltip on the top bar's close button (fullscreen only).
window-quit = 退出 Tango
# Crash handler dialogs (parent process)
crash = 糟糕，Tango 遇到错误并已崩溃！

    报告此崩溃时，请附上以下日志文件：

    { $path }
crash-no-log = 糟糕，Tango 遇到错误并已崩溃！

    { $error }
# Discord rich presence
discord-presence-looking = 正在寻找对战
discord-presence-in-single-player = 单人游戏中
discord-presence-in-lobby = 大厅中
discord-presence-in-progress = 对战进行中
# Top-bar tabs
tab-play = 对战
tab-replays = 录像
tab-patches = 补丁
tab-settings = 设置
# Play selectors
play-no-game = 未选择游戏
save-actions = 存档操作
# Save management
save-open-folder = 打开文件夹
save-duplicate = 创建副本
save-rename = 重命名
save-delete = 删除
save-rename-confirm = 重命名
save-delete-confirm = 删除
save-action-cancel = 取消
save-delete-prompt = 删除 { $name }？
save-name-placeholder = 新名称
save-new = 新建存档
save-new-confirm = 创建
save-template-default = （默认）
empty-scanning-title = 正在扫描游戏库…
empty-scanning-body = 正在读取 ROM、存档和补丁。
# Empty-state hints
empty-no-roms-title = 未找到游戏 ROM
empty-no-roms-body = 将你的 Battle Network / Rockman EXE .gba 文件放入：
empty-no-saves-title = 此游戏没有存档文件
empty-no-saves-body = 将此游戏的 .sav 文件放入：
empty-no-saves-body-web = 添加此游戏的 .sav 文件。
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = 失败
play-no-patch = 无补丁
play-version-placeholder = —
# Play bottom strip
play-link-code = 链接代码（留空则随机生成）
play-training = 训练
training-opponent-view = 对手画面显示
opponent-view-off = 关闭
opponent-view-picture-in-picture = 画中画
opponent-view-stack-horizontally = 水平排列
opponent-view-stack-vertically = 垂直排列
training-swap = 交换位置
play-fight = 战斗
play-cancel = 离开
play-status-connecting = 正在连接匹配服务器…
play-status-direct-connecting = 正在连接对手…
play-status-waiting-opponent = 正在等待对手…
play-status-negotiating = 正在协商…
play-status-failed = 连接失败
play-status-signaling-version-too-old = 此版本的 Tango 过旧，无法进行联机对战。请更新 Tango。
play-status-signaling-version-too-new = 匹配服务器版本过旧，不支持此版本的 Tango。
play-status-signaling-rejected = 匹配服务器拒绝了连接：{ $reason }
play-status-signaling-unreachable = 无法连接到匹配服务器：{ $error }
play-status-signaling-failed = 匹配失败：{ $error }
play-status-peer-connection-failed = 无法连接到对方：{ $error }
play-status-negotiate-expected-hello = 对方未发送预期的握手信息。
play-status-negotiate-version-too-old = 对方运行的是较旧版本的 Tango。
play-status-negotiate-version-too-new = 对方运行的是较新版本的 Tango。
play-status-negotiate-failed = 协商过程中发生错误：{ $error }
lobby-waiting = 等待中…
lobby-no-game = （未选择游戏）
lobby-latency = 延迟：{ $ms } 毫秒
lobby-latency-direct = 延迟（直连）：{ $ms } 毫秒
lobby-latency-relayed = 延迟（中继）：{ $ms } 毫秒
lobby-direct-host = 正在 UDP 端口监听：{ $port }
lobby-direct-connect = 正在通过 UDP 连接：{ $target }
lobby-handshake = 正在交换设置…
lobby-match-type = 对战类型
lobby-frame-delay-suggest = 根据延迟推荐
lobby-no-match-types = （此游戏没有可用的对战类型）
lobby-pick-game-first = 请先选择游戏
lobby-compat-ok = 兼容 — 可以开始对战。
lobby-compat-missing-game = 有一方尚未选择游戏。
lobby-compat-missing-rom = 双方未都安装该游戏或补丁。
lobby-compat-fetching-patch = 正在下载本场对战的补丁…
lobby-compat-fetching-patch-progress = 正在下载本场对战的补丁… { $percent }%
lobby-compat-patch-failed = 无法下载本场对战的补丁
lobby-compat-version-mismatch = 游戏版本不一致（补丁 / ROM 不同）。
lobby-compat-sim-too-old = 本游戏的联机对战在对方的 Tango 版本之后有所变更 — 对方需要更新。
lobby-compat-sim-too-new = 本游戏的联机对战在你的 Tango 版本之后有所变更 — 你需要更新。
lobby-compat-match-mismatch = 对战类型不一致。
lobby-game-mismatch = 双方的游戏不一致
lobby-game-mismatch-theirs = 对手使用的是 { $game }。
lobby-ready = 准备
lobby-unready = 取消准备
lobby-match-starting = 开始中…
lobby-blind-mine = 隐藏配置
lobby-blind-peer-on = 对手正在隐藏其配置。
lobby-blind-self-on = 你正在隐藏自己的配置。
session-opponent = 对手配置
session-self = 我的配置
session-dock-self = 停靠我的配置
session-dock-opponent = 停靠对手配置
session-build-warning-title = 对手的配置无效
session-build-warning-show-violations = 查看违规项
session-build-warning-hide-violations = 隐藏违规项
session-stat-skew = 时钟偏移
session-stat-lead = 领先
session-results-victory = 胜利！
session-results-defeat = 败北
session-results-draw = 平局
session-results-no-contest = 对战结束
session-results-disconnected = 对手已断开连接
session-results-no-rounds = 对战在分出任何回合胜负前就已结束。
session-results-vs = vs { $nickname }
session-results-you = 你
session-results-round = 第 { $number } 回合
session-results-draws = { $count } 个回合以平局结束
session-results-watch-replay = 观看录像
session-results-done = 完成
# Folder pane
save-copy = 复制
copied = 已复制！
# Common
save-empty = 此存档没有该视图的数据。
# Replays
replays-filter-all-games = 所有游戏
replays-filter-any-time = 任意时间
replays-filter-past-day = 过去 24 小时
replays-filter-past-week = 过去一周
replays-filter-past-month = 过去一个月
replays-filter-past-year = 过去一年
replays-filter-search-placeholder = 搜索录像…
replays-analyzing = 正在分析录像…
replays-show-incomplete = 显示未完成
replays-direct-marker = （直连）
replays-watch = 观看
replays-export = 渲染
replays-export-progress = 正在渲染…
replays-export-cancel = 取消
replays-export-cancelling = 正在取消…
replays-export-success = 渲染完成。
replays-export-error = 渲染失败：{ $error }
replays-export-no-ffmpeg = 需要 ffmpeg。请安装后重试。
replays-export-no-rounds = 未选择要导出的回合
replays-export-open = 打开渲染文件
replays-export-scale = 缩放
replays-export-scale-raw = 原始
replays-export-twosided = 双方视角
replays-export-rounds = 回合：
replays-export-setup = 准备
replays-export-rounds-analyzing = 回合：正在分析对战…
replays-export-save-as = 另存为…
playback-close = 关闭
playback-play = 播放
playback-pause = 暂停
playback-next-frame = 下一帧
playback-speed = 速度
playback-speed-custom-screen = 任一方处于自定义画面时 2× 速
playback-input-display = 输入显示 (I)
playback-clip-start = 标记剪辑起点
playback-clip-end = 标记剪辑终点
playback-clip-clear = 清除剪辑标记
playback-clip-export = 导出剪辑
playback-disconnect = 断开连接
playback-disconnect-prompt = 从此对战断开连接？
playback-disconnect-detail = 你将结束与对手的对战。
playback-cancel = 取消
playback-reconnecting = 连接已断开
playback-reconnecting-detail = 正在重新连接…
playback-priming-match = 正在开始对战…
playback-priming-match-detail = 两边的游戏正在启动到战斗画面。
playback-priming-peer = 正在等待对手…
playback-priming-peer-detail = 对方的游戏仍在启动。
playback-priming-replay = 正在开始录像…
playback-priming-replay-detail = 游戏正在启动到战斗画面。
playback-priming-elapsed = { $secs } 秒
replays-select-prompt = 选择一个录像。
replays-streamer-hidden = HP 与芯片记录在直播模式下隐藏。
replays-streamer-show = 显示
replays-queue-add = 加入队列
replays-queue-count = 队列中 { $n } 个
replays-queue-play = 播放队列
replays-queue-clear = 清空队列
replays-queue-missing = 找不到录像文件
replays-queue-up-next = 接下来 { $n } 个
playback-queue-autoplay = 自动播放队列中的下一个
replays-scanning = 正在扫描录像…
play-opponent = 对手
replays-round-count = { $count } 个回合
replays-incomplete = 未完成
play-you = 自己
patches-refresh = 刷新
patches-refreshing = 正在刷新…
patches-refresh-failed = 刷新失败：{ $error }
patches-install = 安装
patches-uninstall = 卸载
patches-installed = 已安装
patches-cancel = 取消下载
replays-patch-downloading = 正在下载该录像的补丁…
replays-patch-downloading-progress = 正在下载该录像的补丁… { $percent }%
replays-patch-download-failed = 无法下载该录像的补丁
replays-watch-in-lobby = 离开大厅后才能观看回放。
patches-downloading = 正在下载…
patches-downloading-progress = 正在下载… { $percent }%
patches-download-failed = 下载失败
patches-retry = 重试
patches-reveal-package = 显示补丁包
patches-open-folder = 打开文件夹
patches-favorite = 收藏
patches-unfavorite = 取消收藏
patches-search-placeholder = 搜索补丁…
patches-filter-all = 全部
patches-filter-installed = 已安装
patches-filter-available = 可用
patches-select-prompt = 选择一个补丁。
patches-scanning = 正在扫描补丁…
patches-readme-placeholder = 此补丁没有 README。
patches-details-authors = 作者：
patches-details-license = 许可证：
patches-details-source = 来源：
patches-details-games = 支持的游戏：
patches-netplay-compatibility = 联机兼容性：
patches-netplay-isolated = 仅限此版本
patches-netplay-vanilla = 可与无补丁的游戏对战
patches-netplay-group = 可与以下对战：{ $group }
# Settings panel
settings-section-general = 常规
settings-section-graphics = 图形
settings-section-netplay = 联机
settings-section-audio = 音频
settings-volume = 音量
settings-nickname = 昵称
settings-language = 语言
settings-streamer-mode = 直播模式
settings-section-about = 关于
settings-about-made-with = 使用的软件
settings-about-show = 致谢与许可证
about-credits = 致谢
about-credits-note = Tango 的制作者
about-font = 字体
about-no-license = 未注明许可证
about-no-license-file = 此软件包未附带许可证文件，其许可证即上方注明的许可证。
settings-section-input = 操作
settings-input-press-key = 请按下按键
settings-input-press-button = 请按下手柄按钮
settings-input-add-key = 添加按键
settings-input-add-button = 添加手柄按钮
settings-input-remove = 移除 { $input }
settings-input-reset = 恢复默认按键
settings-input-keyboard = 键盘
settings-input-controller = 手柄
input-key-move = 移动
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = Start
input-key-select = Select
input-key-mic = 对着麦克风吹气
input-key-speed-up = 快进
input-key-setups = 显示配置
input-gamepad-south = 下方按钮
input-gamepad-east = 右侧按钮
input-gamepad-west = 左侧按钮
input-gamepad-north = 上方按钮
input-gamepad-dpad = 十字键 { $arrow }
input-gamepad-left-stick = 左摇杆 { $arrow }
input-gamepad-right-stick = 右摇杆 { $arrow }
input-gamepad-touchpad = 触摸板
settings-theme = 主题
settings-theme-dark = 深色
settings-theme-light = 浅色
settings-accent = 强调色
settings-accent-tango-green = 探戈绿
settings-accent-megaman-blue = 洛克人蓝
settings-accent-protoman-red = 布鲁斯红
settings-accent-roll-pink = 罗尔粉
settings-accent-gutsman-yellow = 气力人黄
settings-accent-bass-purple = 佛鲁特紫
settings-group-patches = 补丁
settings-matchmaking-endpoint = 匹配服务器地址
settings-data-folder = 数据文件夹
settings-data-folder-change = 更改…
settings-files = 文件
files-add = 添加文件…
files-download = 下载
files-added = 已添加。ROM：{ $roms } · 存档：{ $saves } · 录像：{ $replays }
files-unknown = 不是 ROM、存档或录像的文件：{ $count }
welcome-step-roms-description-web = 选择你的 Battle Network / Rockman EXE ROM（.gba、.nds）。它们会保存在此浏览器中。
welcome-step-roms-description-mobile = 选择你的 Battle Network / Rockman EXE ROM（.gba、.nds）。Tango 会为每个文件保留一份副本。
settings-patch-repo = 补丁仓库
settings-enable-patch-autoupdate = 在后台自动更新补丁
settings-allow-prerelease-upgrades = 检查应用更新时包含预发布版本
settings-netplay-frame-delay = 帧延迟
settings-use-relay = 使用中继服务器
settings-use-relay-auto = 自动
settings-use-relay-always = 总是
settings-use-relay-never = 从不
settings-window-size = 窗口大小
settings-fullscreen = 全屏
settings-video-filter = 视频滤镜
settings-ui-scale = UI 缩放
settings-fractional-scaling = 分数缩放
settings-ds-screen-stacking = 屏幕排列
settings-ds-screen-stacking-horizontal = 水平
settings-ds-screen-stacking-vertical = 垂直
settings-ds-screen-stacking-primary-only = 仅主屏幕
settings-ds-primary-screen = 主屏幕
settings-ds-primary-screen-upper = 上屏
settings-ds-primary-screen-touch = 触摸屏
settings-hide-emulator-border = 隐藏模拟器边框
updater-latest-version = 最新版本：{ $version }
updater-checking = 正在检查更新…
updater-available = Tango v{ $version } 现已推出。
updater-update-now = 立即更新
updater-not-now = 以后再说
updater-up-to-date = v{ $version }（最新）
updater-updating = 正在更新到 Tango v{ $version }…
updater-failed = 无法更新到 Tango v{ $version }。
# Welcome screen
welcome-title = 欢迎使用 Tango！
welcome-subtitle = 开始游玩前，你只需完成几个步骤。
welcome-continue = 继续
welcome-step-roms = 添加你的 ROM
welcome-step-roms-description = 将你的 Battle Network / Rockman EXE .gba 文件放入：
welcome-step-roms-detected = 检测到 { $count } 个 ROM。
welcome-step-nickname = 设置你的昵称
welcome-step-nickname-description = 你可以随时在设置中更改。
welcome-open-folder = 打开 ROM 文件夹
welcome-roms-needed = 继续前请至少添加一个 ROM。
# Common actions
rescan = 重新扫描
save-review = 查看
save-tab-navicust = 领航定制
save-tab-folder = 卡组
save-tab-patch-cards = 改造卡
save-tab-auto-battle-data = 自动战斗数据
save-file = 文件{ $num }
folder-group = 按芯片分组
folder-group-short = 分组
save-copy-image = 复制为图片
save-edit = 编辑
save-edit-save = 保存
save-edit-cancel = 取消
folder-edit-folder = 卡组
folder-class-standard = 标准
folder-count-chips = 芯片
folder-count-navi = 领航员
folder-count-mega = MEGA
folder-count-giga = GIGA
folder-count-dark = 黑暗
folder-count-regular = 常规
folder-count-tag = 搭档
folder-count-run = MB
folder-count-slot-in = 插入
build-chip-unknown = 芯片#{ $id }
build-patch-card-unknown = 改造卡#{ $id }
build-navicust-part-unknown = NaviCust部件#{ $id }
build-violation-navicust-materialization = 实体化的NaviCust网格与已安装部件不匹配。
build-violation-chip-illegal-for-program-deck = 此卡槽不能使用该程序芯片。
build-violation-program-deck-exceeds-memory = 连线卡组占用{ $used }MB；容量为{ $limit }MB。
build-violation-slot-in-chip-exceeds-memory = 此SLOT IN芯片占用{ $used }MB；上限为{ $limit }MB。
build-violation-program-deck-missing-navi = 程序卡组没有有效的领航员芯片。
build-violation = { $subject }：{ $reason }
build-violation-patch-cards-exceed-memory = 改造卡总内存：{ $used }MB；上限为{ $limit }MB。
build-violation-patch-card4-wrong-slot-reason = 安装在改造卡槽{ $actual_slot }；应位于{ $expected_slot }。
build-violation-patch-card4-not-in-catalog-reason = 改造卡槽{ $actual_slot }不在此游戏的目录中。
build-violation-folder-not-full = 卡组中有 { $used } 张芯片，需要 { $required } 张。
build-violation-chip-illegal-for-game = 此发行版中没有。
build-violation-chip-other-version = 来自{ $other }；在{ $version }中不可用。
build-violation-chip-code-unavailable = 此代码不适用于该芯片。
build-violation-too-many-copies-of-chip = 已安装 { $used } 张；上限为 { $limit } 张。
build-violation-too-many-navi-chips = 卡组中有 { $used } 张领航员芯片；上限为 { $limit } 张。
build-violation-too-many-mega-chips = 卡组中有 { $used } 张MEGA芯片；上限为 { $limit } 张。
build-violation-too-many-giga-chips = 卡组中有 { $used } 张GIGA芯片；上限为 { $limit } 张。
build-violation-too-many-dark-chips = 卡组中有 { $used } 张黑暗芯片；上限为 { $limit } 张。
build-violation-regular-chip-exceeds-memory = 常规芯片占用 { $used }MB；上限为 { $limit }MB。
build-violation-tag-chips-exceed-memory = 搭档芯片共占用 { $used }MB；上限为 { $limit }MB。
build-violation-navicust-invalid-shape-reason = 以无效形状放置在网格中。
save-edit-sort = 排序
save-edit-clear = 全部清除
folder-sort-id = ID
folder-sort-name = 名称
folder-sort-code = 代码
folder-sort-attack = 攻击力
folder-sort-ap = AP
folder-sort-element = 属性
folder-sort-mb = MB
folder-sort-hp = HP
folder-sort-sp = SP
navi-base-hp = HP
navi-buster-attack = 攻击
navi-buster-rapid = 连射
navi-buster-charge = 蓄力
navicust-edit-grid = 领航定制
navicust-edit-rotate = 旋转
navicust-edit-compress = 压缩
navicust-edit-uncompress = 解压
navicust-board = 网格
navicust-command-line = 命令行
navicust-plus-part = 加成零件
navicust-out-of-bounds = 出界
navicust-color = 选择颜色
navicust-size = 大小
navicust-in-hand = 移动中
navicust-put-away = 放回
navicust-click-to-put-away = 点击即可放回
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = 名称
patch-card-sort-mb = MB
patch-card4-none = 无
mod-card-max-hp = HP+{ $amount }
mod-card-buster-attack = 子弹攻击力{ $level }
mod-card-b-button = B键：{ $shot }
mod-card-b-charge = 集气射击：{ $shot }
mod-card-b-left = B+←：{ $shot }
mod-card-custom = 改装+{ $amount }
mod-card-mega-folder = MEGA文件+{ $amount }
mod-card-giga-folder = GIGA文件+{ $amount }
mod-card-triple-supporter = 莱西・比特・探戈
mod-card-full-synchro = 开场完全同步
mod-card-all-guard = 全部防御
mod-card-panel-step = { $panel ->
    [broken] 地面转换：洞穴
    [cracked] 地面转换：裂痕
    [metal] 地面转换：金属
   *[holy] 地面转换：神圣
}
mod-card-aura = { $aura ->
    [barrier-100] 开场防护罩100
    [barrier-200] 开场防护罩200
   *[life-aura] 开场生命灵光
}
mod-card-soul = { $soul ->
    [roll] 以萝露之魂开始
    [guts] 以气力之魂开始
    [wind] 以风之魂开始
    [search] 以侦察之魂开始
    [fire] 以火焰之魂开始
    [thunder] 以闪电之魂开始
    [proto] 以布鲁斯之魂开始
    [number] 以数字之魂开始
    [metal] 以金属之魂开始
    [junk] 以废铁之魂开始
    [aqua] 以水之魂开始
   *[wood] 以木之魂开始
}
mod-card-color = { $color ->
    [red] 洛克人颜色：红色
    [yellow] 洛克人颜色：黄色
    [white] 洛克人颜色：白色
   *[green] 洛克人颜色：绿色
}
mod-card-pet-menu = { $color ->
    [blue] PET画面颜色：蓝色
    [pink] PET画面颜色：粉红色
    [green] PET画面颜色：绿色
   *[black] PET画面颜色：黑色
}
mod-card-shot = { $shot ->
    [zap-ring] 电磁环
    [water-gun] 泡沫散弹
    [flower] 挑衅
    [reflect] 反射
    [guts-machine-gun] 气力机枪
    [trap] 反芯片
    [cracked-panel] 裂缝子弹
    [poison-panel] 毒气子弹
    [grass-panel] 草地子弹
   *[ice-panel] 冰冻子弹
}
mod-card-bug = { $bug ->
    [confused] 边界移动BUG+1
    [auto-move] 边界移动BUG+2
    [hp] 战斗HP BUG+{ $amount }
    [custom-hp] 改装HP BUG+1
    [custom-less] 改装HP BUG+2
   *[poison-step] 地面BUG+3
}
auto-battle-data-secondary-standard-chips = 标准芯片（副）
auto-battle-data-standard-chips = 标准芯片
auto-battle-data-mega-chips = MEGA 芯片
auto-battle-data-giga-chip = GIGA 芯片
auto-battle-data-combos = 连段
auto-battle-data-program-advance = 程序进阶
auto-battle-data-edit-used = 已使用
auto-battle-data-edit-secondary = 副
save-tab-program-deck = 程序卡组
save-tab-party = 队伍
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = 插入 { $max }MB
party-partners = 伙伴
party-in-party = 已在队伍中
party-free = 空闲
party-needs-slots = 需要 { $count } 个槽位
bn5ds-leader = 队长
bn5ds-team-none = (无)
bn5ds-chip-attack = 芯片
bn5ds-partycust-empty = 没有程序
build-violation-partycust-gauge = 自定义量表已使用 {$used}/{$limit} 格。
build-violation-partycust-gauge-with-program = 此程序占用{ $cost }格；总计{ $used }格；上限为{ $limit }格。
build-violation-partycust-copies = 已装备 {$used} 次；上限为 {$limit} 次。
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = 选择游戏
play-saves-count = { $count } 个存档
play-no-rom = 未找到 ROM
play-patch = 补丁
play-version = 版本
play-solo = 单人游玩
save-error-empty = 请输入名称。
save-error-invalid = 不能使用此名称。
save-error-exists = 已有同名存档。
save-error-failed = 操作失败：{ $error }
hint-move = 移动
hint-choose = 选择
hint-back = 返回
hint-close = 关闭
hint-cancel = 取消
hint-game = 选择游戏
hint-tab = 切换标签页
hint-copy = 复制
session-resume = 继续
session-quit = 退出游戏
session-failed = 游戏无法启动
session-failed-close = 确定
hint-menu = 菜单
replay-seek = 跳转
replay-controls = 控制
replay-key-space = 空格
replay-stop = 停止观看
replay-missing-rom = 库中缺少所需的游戏。
hint-setting = 更改设置
lobby-is-ready = 已准备
lobby-not-ready = 未准备
lobby-code-label = 连接码
lobby-send-code = 把它发给对手。
lobby-copy = 复制
lobby-copied = 已复制
lobby-match = 对战
lobby-link = 连接
lobby-not-connected = 未连接
lobby-on = 开
lobby-off = 关
hint-drop = 放下
hint-place = 放置
hint-replace = 替换
hint-regular = 常规
hint-tag = 标签
hint-reorder = 移动
hint-remove = 移除
hint-pick-up = 拿起
hint-put-in = 放入
hint-take = 拿取
hint-add = 添加
edit-navi = 领航员
edit-search = 搜索…
edit-card-installed = 已安装
edit-card-needs = 需要 { $mb }MB
edit-library = 芯片库
edit-cards = 卡片
edit-not-legal = 此配置违反了游戏规则。
edit-other-versions = 显示其他版本的芯片
edit-cant-save = 无法保存：{ $problem }
edit-save-anyway-title = 此配置违反了游戏规则。仍要保存吗？
edit-save-anyway-body = 对战中，对手会收到你的配置无效的提示，并可查看原因。
edit-save-anyway = 仍然保存
edit-no-regular = 此游戏没有常规芯片。
edit-no-tag = 此游戏没有标签芯片。
edit-tag-not-regular = 标签芯片不能作为常规芯片。
edit-regular-not-tag = 常规芯片不能作为标签芯片。
edit-navicust-full = NaviCust 已满。
edit-folder-full = 卡组已满。
edit-add-chips = 添加芯片
edit-no-chips-found = 没有找到芯片。
edit-no-cards-found = 没有找到卡片。
edit-no-programs-found = 没有找到程序。
edit-all = 全部
edit-part-doesnt-fit = 放不下。
edit-not-saved = 存档未写入：{ $error }
edit-discard-title = 放弃更改？
edit-discard = 放弃
edit-keep-editing = 继续编辑
hint-switch = 开/关
hint-count = 次数
hint-type-count = 输入次数
hint-zero = 归零
edit-slot = 槽位
edit-effects = 效果
edit-bugs = BUG
edit-slots = 槽位
edit-empty = 空
edit-up = 上
edit-down = 下
edit-cost = 消耗
edit-programs = 程序
edit-solid-parts = 实心零件
edit-plus-parts = 加成零件
edit-file = 文件
edit-armor = 装甲
edit-style = 形态
edit-style-off-color = 异色零件过多
edit-ex-code = EX代码
edit-ex-code-none = 无
edit-part-copies = 同一程序的其他零件以这种压缩状态放不下。
navicust-bug = { $bug ->
    [movement] 移动BUG
    [hp] 战斗HP BUG
    [custom-hp] 改装HP BUG
    [panel] 地面BUG
    [buster] 强化枪BUG
    [shot] B键射击BUG
    [gauge] 改装槽变慢
    [encounters] 遇敌增加
    [support] 无支援领航员
    [result] 只掉金钱
    [auto-chips] 芯片自动使用
    [poison-step] 走过留下毒地面
    [half-hp] HP减半
   *[custom] 改装−{ $amount }
}
replays-chart-none = 此回放没有 HP 图表。
link-connection = 连接
link-jitter = 抖动
link-seat = 席位
link-round-trip = 往返
link-rollback = 回滚深度
link-speed = 速度
