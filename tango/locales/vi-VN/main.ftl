# Everything Tango says, in this language.

# Endonym for this locale; shown in the language picker.
LANGUAGE = Tiếng Việt
window-title = Tango
    .running = Tango (đang chạy)
# Tooltip on the top bar's close button (fullscreen only).
window-quit = Thoát Tango
crash =
    Tango đã gặp lỗi và ngừng hoạt động!

    Khi báo lỗi, hãy đính kèm file log sau đây:

    {$path}
crash-no-log =
    Tango đã gặp lỗi và ngừng hoạt động!

    {$error}
discord-presence-looking = Đang tìm trận
discord-presence-in-single-player = Trong chế độ 1 người chơi
discord-presence-in-lobby = Trong hàng chờ
discord-presence-in-progress = Trận đấu đang diễn ra
# === translations ===
tab-play = Chơi
tab-replays = Replay
tab-patches = Bản vá
tab-settings = Cài đặt
play-no-game = Chưa chọn game
save-actions = Thao tác với bản lưu
save-open-folder = Mở thư mục
save-duplicate = Nhân đôi
save-rename = Đổi tên
save-delete = Xóa
save-rename-confirm = Đổi tên
save-delete-confirm = Xóa
save-action-cancel = Hủy
save-delete-prompt = Xóa { $name }?
save-name-placeholder = Tên mới
save-new = Save mới
save-new-confirm = Tạo
save-template-default = (mặc định)
empty-scanning-title = Đang quét thư viện…
empty-scanning-body = Đang đọc ROM, save và bản vá.
empty-no-roms-title = Không tìm thấy ROM nào
empty-no-roms-body = Đặt các tệp .gba Battle Network / Rockman EXE của bạn vào:
empty-no-saves-title = Không có save cho game này
empty-no-saves-body = Đặt tệp .sav cho game này vào:
empty-no-saves-body-web = Thêm một tệp .sav cho trò chơi này.
play-patch-downloading = …
play-patch-downloading-progress = { $percent }%
play-patch-download-failed = thất bại
play-no-patch = Không bản vá
play-version-placeholder = —
play-link-code = Mã kết nối (để trống để tạo mã ngẫu nhiên)
play-training = Luyện tập
training-opponent-view = Hiển thị đối thủ
opponent-view-off = Tắt
opponent-view-picture-in-picture = Hình trong hình
opponent-view-stack-horizontally = Xếp ngang
opponent-view-stack-vertically = Xếp dọc
training-swap = Đổi bên
play-fight = Đấu!
play-cancel = Hủy
play-status-connecting = Đang kết nối tới máy chủ ghép trận…
play-status-direct-connecting = Đang kết nối tới đối thủ…
play-status-waiting-opponent = Đang đợi đối thủ…
play-status-negotiating = Đang thương lượng…
play-status-failed = Kết nối thất bại
play-status-signaling-version-too-old = Phiên bản Tango này quá cũ để chơi trực tuyến. Vui lòng cập nhật Tango.
play-status-signaling-version-too-new = Máy chủ ghép trận đã lỗi thời so với phiên bản Tango này.
play-status-signaling-rejected = Máy chủ ghép trận đã từ chối kết nối: { $reason }
play-status-signaling-unreachable = Không thể kết nối tới máy chủ ghép trận: { $error }
play-status-signaling-failed = Ghép trận thất bại: { $error }
play-status-peer-connection-failed = Không thể kết nối tới người chơi kia: { $error }
play-status-negotiate-expected-hello = Người chơi kia không gửi tín hiệu bắt tay mong đợi.
play-status-negotiate-version-too-old = Người chơi kia đang dùng phiên bản Tango cũ hơn.
play-status-negotiate-version-too-new = Người chơi kia đang dùng phiên bản Tango mới hơn.
play-status-negotiate-failed = Đã xảy ra lỗi trong khi đàm phán: { $error }
lobby-waiting = Đang đợi…
lobby-no-game = (chưa chọn game)
lobby-latency = Ping: { $ms } ms
lobby-latency-direct = Ping (trực tiếp): { $ms } ms
lobby-latency-relayed = Ping (chuyển tiếp): { $ms } ms
lobby-direct-host = Đang lưu trữ trên cổng UDP: { $port }
lobby-direct-connect = Đang kết nối qua UDP: { $target }
lobby-handshake = Trao đổi cài đặt…
lobby-match-type = Kiểu trận
lobby-frame-delay-suggest = Đề xuất theo ping
lobby-no-match-types = (không có kiểu trận cho game này)
lobby-pick-game-first = Chọn game trước đã
lobby-compat-ok = Tương thích — sẵn sàng chơi.
lobby-compat-missing-game = Một bên chưa chọn game.
lobby-compat-missing-rom = Game hoặc bản vá chưa được cài ở cả hai bên.
lobby-compat-fetching-patch = Đang tải bản vá cho trận này…
lobby-compat-fetching-patch-progress = Đang tải bản vá cho trận này… { $percent }%
lobby-compat-patch-failed = Không tải được bản vá cho trận này
lobby-compat-version-mismatch = Phiên bản game không khớp (khác bản vá / ROM).
lobby-compat-sim-too-old = Netplay của game này đã thay đổi kể từ phiên bản Tango của đối thủ — họ cần cập nhật.
lobby-compat-sim-too-new = Netplay của game này đã thay đổi kể từ phiên bản Tango của bạn — bạn cần cập nhật.
lobby-compat-match-mismatch = Kiểu trận không khớp.
lobby-game-mismatch = Game của hai bên không khớp
lobby-game-mismatch-theirs = Đối thủ đang dùng { $game }.
lobby-ready = Sẵn sàng
lobby-unready = Chưa sẵn sàng
lobby-match-starting = Đang bắt đầu…
lobby-blind-mine = Ẩn thiết lập
lobby-blind-peer-on = Đối thủ đang ẩn thiết lập.
lobby-blind-self-on = Bạn đang ẩn thiết lập.
session-opponent = Thiết lập đối thủ
session-self = Thiết lập của tôi
session-dock-self = Ghim thiết lập của tôi
session-dock-opponent = Ghim thiết lập đối thủ
session-build-warning-title = Đối thủ có thiết lập không hợp lệ
session-build-warning-show-violations = Xem các vi phạm
session-build-warning-hide-violations = Ẩn các vi phạm
session-stat-skew = Độ lệch
# Reconnect / data folder / save-view tabs
session-stat-lead = Dẫn trước
session-results-victory = Chiến thắng!
session-results-defeat = Thất bại
session-results-draw = Hòa
session-results-no-contest = Trận đấu đã kết thúc
session-results-disconnected = Đối thủ đã ngắt kết nối
session-results-no-rounds = Trận đấu kết thúc trước khi có vòng nào được phân định.
session-results-vs = vs { $nickname }
session-results-you = Bạn
session-results-round = Vòng { $number }
session-results-draws = { $count } vòng kết thúc với kết quả hòa
session-results-watch-replay = Xem replay
session-results-done = Xong
save-copy = Sao chép
copied = Đã sao chép!
# Patch card editor
save-empty = Save này không có dữ liệu cho mục này.
replays-filter-all-games = Tất cả game
replays-filter-any-time = Mọi lúc
replays-filter-past-day = 24 giờ qua
replays-filter-past-week = Tuần qua
replays-filter-past-month = Tháng qua
replays-filter-past-year = Năm qua
replays-filter-search-placeholder = Tìm kiếm replay…
replays-analyzing = Đang phân tích replay…
replays-show-incomplete = Hiện chưa hoàn tất
replays-direct-marker = (trực tiếp)
replays-watch = Xem
replays-export = Xuất
replays-export-progress = Đang render…
replays-export-cancel = Hủy
replays-export-cancelling = Đang hủy…
replays-export-success = Render đã hoàn tất.
replays-export-error = Render thất bại: { $error }
replays-export-no-ffmpeg = cần có ffmpeg. Hãy cài đặt rồi thử lại.
replays-export-no-rounds = chưa chọn vòng nào để xuất
replays-export-open = Mở
replays-export-scale = Tỷ lệ
replays-export-scale-raw = thô
replays-export-twosided = Hai phía
replays-export-rounds = Vòng:
replays-export-setup = Chuẩn bị
replays-export-rounds-analyzing = Vòng: đang phân tích trận đấu…
replays-export-save-as = Lưu thành…
playback-close = Đóng
playback-play = Phát
playback-pause = Tạm dừng
playback-next-frame = Khung hình tiếp theo
playback-speed = Tốc độ
playback-speed-custom-screen = 2× trong màn hình Custom của bất kỳ bên nào
playback-input-display = Hiển thị nút bấm (I)
playback-clip-start = Đánh dấu điểm đầu clip
playback-clip-end = Đánh dấu điểm cuối clip
playback-clip-clear = Xóa đánh dấu clip
playback-clip-export = Xuất clip
playback-disconnect = Ngắt kết nối
playback-disconnect-prompt = Ngắt kết nối khỏi trận này?
playback-disconnect-detail = Bạn sẽ kết thúc trận đấu với đối thủ.
playback-cancel = Hủy
playback-reconnecting = Mất kết nối
playback-reconnecting-detail = Đang kết nối lại…
playback-priming-match = Đang bắt đầu trận đấu…
playback-priming-match-detail = Cả hai game đang khởi động đến trận chiến.
playback-priming-peer = Đang chờ đối thủ…
playback-priming-peer-detail = Game của họ vẫn đang khởi động.
playback-priming-replay = Đang bắt đầu replay…
playback-priming-replay-detail = Các game đang khởi động đến trận chiến.
playback-priming-elapsed = { $secs } giây
replays-select-prompt = Chọn một replay.
replays-streamer-hidden = Lịch sử HP và chip bị ẩn trong chế độ streamer.
replays-streamer-show = Hiện
replays-queue-add = Thêm vào hàng đợi
replays-queue-count = { $n } trong hàng đợi
replays-queue-play = Phát hàng đợi
replays-queue-clear = Xóa hàng đợi
replays-queue-missing = Không tìm thấy tệp replay
replays-queue-up-next = { $n } tiếp theo
playback-queue-autoplay = Tự động phát replay tiếp theo trong hàng đợi
replays-scanning = Đang quét replay…
play-opponent = Đối thủ
replays-round-count = { $count } vòng
replays-incomplete = chưa hoàn tất
play-you = Bạn
patches-refresh = Làm mới
patches-refreshing = Đang làm mới…
patches-refresh-failed = Làm mới thất bại: { $error }
patches-install = Cài đặt
patches-uninstall = Gỡ bỏ
patches-installed = Đã cài đặt
patches-cancel = Hủy tải xuống
replays-patch-downloading = Đang tải bản vá của replay này…
replays-patch-downloading-progress = Đang tải bản vá của replay này… { $percent }%
replays-patch-download-failed = Không tải được bản vá của replay này
replays-watch-in-lobby = Rời phòng chờ để xem bản phát lại.
patches-downloading = Đang tải xuống…
patches-downloading-progress = Đang tải xuống… { $percent }%
patches-download-failed = Tải xuống thất bại
patches-retry = Thử lại
patches-reveal-package = Hiện gói
patches-open-folder = Mở thư mục
patches-favorite = Yêu thích
patches-unfavorite = Bỏ yêu thích
patches-search-placeholder = Tìm bản vá…
patches-filter-all = Tất cả
patches-filter-installed = Đã cài đặt
patches-filter-available = Có sẵn
patches-select-prompt = Chọn một bản vá.
patches-scanning = Đang quét bản vá…
patches-readme-placeholder = Bản vá này không có README.
patches-details-authors = Tác giả:
patches-details-license = Giấy phép:
    .all-rights-reserved = Đã đăng kí bản quyền tác giả
patches-details-source = Website:
patches-details-games = Các game được hỗ trợ:
patches-netplay-compatibility = Tương thích netplay:
patches-netplay-isolated = Chỉ phiên bản này
patches-netplay-vanilla = Chơi được với bản game gốc
patches-netplay-group = Chơi được với: { $group }
settings-section-general = Chung
settings-section-graphics = Hiển thị
settings-section-netplay = Netplay
settings-section-audio = Âm thanh
settings-volume = Âm lượng
settings-nickname = Nickname
settings-language = Ngôn ngữ
settings-streamer-mode = Chế độ streamer
settings-section-about = Giới thiệu
settings-about-made-with = Được tạo bằng
settings-about-show = Ghi công và giấy phép
about-credits = Ghi công
about-credits-note = Những người làm ra Tango
about-font = Phông chữ
about-no-license = Không ghi giấy phép
about-no-license-file = Gói này không kèm tệp giấy phép. Giấy phép là giấy phép nêu ở trên.
settings-section-input = Điều khiển
settings-input-press-key = Nhấn phím
settings-input-press-button = Nhấn nút
settings-input-add-key = Thêm phím
settings-input-add-button = Thêm nút
settings-input-remove = Bỏ { $input }
settings-input-reset = Đặt lại điều khiển
settings-input-keyboard = Bàn phím
settings-input-controller = Tay cầm
input-key-move = Di chuyển
input-key-a = A
input-key-b = B
input-key-x = X
input-key-y = Y
input-key-l = L
input-key-r = R
input-key-start = Start
input-key-select = Select
input-key-mic = Thổi vào micrô
input-key-speed-up = Tua nhanh
input-key-setups = Hiện thiết lập
input-gamepad-south = Nút dưới
input-gamepad-east = Nút phải
input-gamepad-west = Nút trái
input-gamepad-north = Nút trên
input-gamepad-dpad = D-pad { $arrow }
input-gamepad-left-stick = Cần trái { $arrow }
input-gamepad-right-stick = Cần phải { $arrow }
input-gamepad-touchpad = Bàn cảm ứng
settings-theme = Giao diện
settings-theme-dark = Tối
settings-theme-light = Sáng
settings-accent = Màu nhấn
settings-accent-tango-green = Xanh lá Tango
settings-accent-megaman-blue = Xanh dương MegaMan
settings-accent-protoman-red = Đỏ ProtoMan
settings-accent-roll-pink = Hồng Roll
settings-accent-gutsman-yellow = Vàng GutsMan
settings-accent-bass-purple = Tím Bass
settings-group-patches = Bản vá
settings-matchmaking-endpoint = Điểm cuối tạo trận đấu
settings-data-folder = Thư mục dữ liệu
settings-data-folder-change = Thay đổi…
settings-files = Tệp
files-add = Thêm tệp…
files-download = Tải xuống
files-added = Đã thêm. ROM: { $roms } · Bản lưu: { $saves } · Replay: { $replays }
files-unknown = Không phải ROM, bản lưu hay replay: { $count }
welcome-step-roms-description-web = Chọn các ROM Battle Network / Rockman EXE (.gba, .nds) của bạn. Trình duyệt này sẽ lưu giữ chúng.
welcome-step-roms-description-mobile = Chọn các ROM Battle Network / Rockman EXE (.gba, .nds) của bạn. Tango giữ một bản sao của mỗi ROM.
settings-patch-repo = Kho lưu trữ bản vá
settings-enable-patch-autoupdate = Bật tự động cập nhật
settings-allow-prerelease-upgrades = Bao gồm bản thử nghiệm khi kiểm tra
settings-netplay-frame-delay = Độ trễ khung hình
settings-use-relay = Dùng máy chủ chuyển tiếp
settings-use-relay-auto = Tự động
settings-use-relay-always = Luôn luôn
settings-use-relay-never = Không bao giờ
settings-window-size = Kích thước cửa sổ
settings-fullscreen = Toàn màn hình
settings-video-filter = Bộ lọc ảnh
    .null = Không
    .hq2x = hq2x
    .hq3x = hq3x
    .hq4x = hq4x
    .mmpx = MMPX
settings-ui-scale = Tỉ lệ giao diện
settings-fractional-scaling = Tỉ lệ phân số
settings-ds-screen-stacking = Bố cục màn hình
settings-ds-screen-stacking-horizontal = Ngang
settings-ds-screen-stacking-vertical = Dọc
settings-ds-screen-stacking-primary-only = Chỉ màn hình chính
settings-ds-primary-screen = Màn hình chính
settings-ds-primary-screen-upper = Màn hình trên
settings-ds-primary-screen-touch = Màn hình cảm ứng
settings-hide-emulator-border = Ẩn viền giả lập
updater-latest-version = Phiên bản mới nhất: { $version }
updater-checking = Đang kiểm tra bản cập nhật…
updater-available = Đã có Tango v{ $version }.
updater-update-now = Cập nhật ngay
updater-not-now = Để sau
updater-up-to-date = v{ $version } (đã cập nhật)
updater-updating = Đang cập nhật lên Tango v{ $version }…
updater-failed = Không thể cập nhật lên Tango v{ $version }.
welcome-title = Chào mừng đến với Tango!
welcome-subtitle = Còn vài bước nữa trước khi bạn bắt đầu chơi.
welcome-continue = Đã xong!
welcome-step-roms = Thêm ROM của bạn
welcome-step-roms-description = Đặt các tệp .gba Battle Network / Rockman EXE của bạn vào:
welcome-step-roms-detected = Đã phát hiện { $count } ROM.
welcome-step-nickname = Đặt biệt danh
welcome-step-nickname-description = Bạn có thể đổi bất cứ lúc nào trong Cài đặt.
# Auto Battle Data editor
welcome-open-folder = Mở thư mục
welcome-roms-needed = Thêm ít nhất một ROM để tiếp tục.
rescan = Quét lại
save-review = Xem
save-tab-navicust = NaviCust
save-tab-folder = Folder
save-tab-patch-cards = Patch Cards
save-tab-auto-battle-data = Auto Battle Data
save-file = Tệp { $num }
folder-group = Nhóm theo chip
folder-group-short = Gộp
save-copy-image = Sao chép thành ảnh
save-edit = Sửa
save-edit-save = Lưu
save-edit-cancel = Hủy
folder-edit-folder = Folder
folder-class-standard = Thường
folder-count-chips = Chip
folder-count-navi = Navi
folder-count-mega = Mega
folder-count-giga = Giga
folder-count-dark = Dark
folder-count-regular = Reg
folder-count-tag = Tag
folder-count-run = MB
folder-count-slot-in = Slot-in
build-chip-unknown = Chip số { $id }
build-patch-card-unknown = Patch Card số { $id }
build-navicust-part-unknown = Bộ phận NaviCust số { $id }
build-violation-navicust-materialization = Lưới NaviCust đã tạo không khớp với các bộ phận được lắp.
build-violation-chip-illegal-for-program-deck = Chip chương trình không hợp lệ cho ô deck này.
build-violation-program-deck-exceeds-memory = Deck nối dây dùng { $used }MB; dung lượng là { $limit }MB.
build-violation-slot-in-chip-exceeds-memory = Chip SLOT IN này dùng { $used }MB; giới hạn là { $limit }MB.
build-violation-program-deck-missing-navi = Deck chương trình không có chip Navi hợp lệ.
build-violation = { $subject }: { $reason }
build-violation-patch-cards-exceed-memory = Tổng bộ nhớ Patch Card: { $used }MB; giới hạn là { $limit }MB.
build-violation-patch-card4-wrong-slot-reason = Được cài vào ô Mod Card { $actual_slot }; thuộc ô { $expected_slot }.
build-violation-patch-card4-not-in-catalog-reason = Ô Mod Card { $actual_slot } không có trong danh mục của trò chơi này.
build-violation-folder-not-full = Folder có { $used } trong số { $required } chip bắt buộc.
build-violation-chip-illegal-for-game = Không có trong bản phát hành này của trò chơi.
build-violation-chip-other-version = Từ { $other }; không hợp lệ trong { $version }.
build-violation-chip-code-unavailable = Mã này không khả dụng cho chip này.
build-violation-too-many-copies-of-chip = Đã cài { $used } bản sao; giới hạn là { $limit }.
build-violation-too-many-navi-chips = Folder có { $used } chip Navi; giới hạn là { $limit }.
build-violation-too-many-mega-chips = Folder có { $used } chip Mega; giới hạn là { $limit }.
build-violation-too-many-giga-chips = Folder có { $used } chip Giga; giới hạn là { $limit }.
build-violation-too-many-dark-chips = Folder có { $used } chip Dark; giới hạn là { $limit }.
build-violation-regular-chip-exceeds-memory = Chip Reg dùng { $used }MB; giới hạn là { $limit }MB.
build-violation-tag-chips-exceed-memory = Các chip Tag dùng { $used }MB; giới hạn là { $limit }MB.
build-violation-navicust-invalid-shape-reason = Được đặt trên lưới với hình dạng không hợp lệ.
save-edit-sort = Sắp xếp
save-edit-clear = Xóa tất cả
folder-sort-id = ID
folder-sort-name = Tên
folder-sort-code = Mã
folder-sort-attack = Tấn công
folder-sort-ap = AP
folder-sort-element = Hệ
folder-sort-mb = MB
folder-sort-hp = HP
folder-sort-sp = SP
navi-base-hp = HP
navi-buster-attack = Tấn công
navi-buster-rapid = Tốc độ bắn
navi-buster-charge = Tích lực
navicust-edit-grid = NaviCust
navicust-edit-rotate = Xoay
navicust-edit-compress = Nén
navicust-edit-uncompress = Bỏ nén
navicust-board = Bảng
navicust-command-line = Dòng lệnh
navicust-plus-part = Mảnh cộng
navicust-out-of-bounds = Ngoài bảng
navicust-color = Màu
navicust-size = Kích thước
navicust-in-hand = Đang cầm
navicust-put-away = Cất đi
navicust-click-to-put-away = Nhấp để cất đi
patch-card-edit-mb = { $mb }MB / { $limit }MB
patch-card-sort-id = ID
patch-card-sort-name = Tên
patch-card-sort-mb = MB
patch-card4-none = Không
mod-card-max-hp = HP tối đa +{ $amount }
mod-card-buster-attack = Sức tấn công Buster { $level }
mod-card-b-button = Nút B: { $shot }
mod-card-b-charge = B tích lực: { $shot }
mod-card-b-left = B + ←: { $shot }
mod-card-custom = Custom +{ $amount }
mod-card-mega-folder = Mega chips +{ $amount }
mod-card-giga-folder = Giga chips +{ $amount }
mod-card-triple-supporter = Triple Supporter
mod-card-full-synchro = Full Synchro
mod-card-all-guard = All Guard
mod-card-panel-step = { $panel ->
    [broken] Bước chân: ô vỡ
    [cracked] Bước chân: ô nứt
    [metal] Bước chân: ô kim loại
   *[holy] Bước chân: ô thánh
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
    [red] MegaMan đỏ
    [yellow] MegaMan vàng
    [white] MegaMan trắng
   *[green] MegaMan xanh lá
}
mod-card-pet-menu = { $color ->
    [blue] Menu PET: xanh dương
    [pink] Menu PET: hồng
    [green] Menu PET: xanh lá
   *[black] Menu PET: đen
}
mod-card-shot = { $shot ->
    [zap-ring] Zap Ring
    [water-gun] Súng nước
    [flower] Hoa
    [reflect] Phản đòn
    [guts-machine-gun] Guts Machine Gun
    [trap] Chip bẫy ngẫu nhiên
    [cracked-panel] Ô nứt
    [poison-panel] Ô độc
    [grass-panel] Ô cỏ
   *[ice-panel] Ô băng
}
mod-card-bug = { $bug ->
    [confused] Bắt đầu trận bị rối loạn
    [auto-move] Tự động tiến lên
    [hp] Lỗi HP
    [custom-hp] Lỗi HP màn hình Custom
    [custom-less] Custom −1
   *[poison-step] Bước chân: ô độc
}
auto-battle-data-secondary-standard-chips = Standard chips (secondary)
auto-battle-data-standard-chips = Standard chips
auto-battle-data-mega-chips = Mega chips
auto-battle-data-giga-chip = Giga chip
auto-battle-data-combos = Combo
auto-battle-data-program-advance = Program advance
auto-battle-data-edit-used = Đã dùng
auto-battle-data-edit-secondary = Phụ
save-tab-program-deck = Program Deck
save-tab-party = Đội
deck-mb = { $used }/{ $capacity }MB
deck-mb-uncapped = { $used }MB
deck-slot-in = Slot-in { $max }MB
party-partners = Đồng đội
party-in-party = Đã trong đội
party-free = Trống
party-needs-slots = Cần { $count } ô
bn5ds-leader = Đội trưởng
bn5ds-team-none = (không có)
bn5ds-chip-attack = Chip
bn5ds-partycust-empty = Không có chương trình
build-violation-partycust-gauge = Thanh Tùy chỉnh dùng {$used}/{$limit} khối.
build-violation-partycust-gauge-with-program = Chương trình này dùng { $cost } khối; tổng là { $used }; giới hạn là { $limit }.
build-violation-partycust-copies = Đã trang bị {$used} lần; giới hạn là {$limit}.
# What the Slint app says that Tango's own files (tango/locales,
# tango-gamesupport-common-ui/locales) have no word for.
play-choose-game = Chọn game
play-saves-count = { $count } save
play-no-rom = Không tìm thấy ROM
play-patch = Bản vá
play-version = Phiên bản
play-solo = Chơi một mình
save-error-empty = Hãy nhập tên.
save-error-invalid = Không thể dùng tên này.
save-error-exists = Đã có save trùng tên.
save-error-failed = Không thành công: { $error }
hint-move = Di chuyển
hint-choose = Chọn
hint-back = Quay lại
hint-close = Đóng
hint-cancel = Hủy
hint-game = Chọn game
hint-tab = Đổi thẻ
hint-copy = Sao chép
session-resume = Tiếp tục
session-quit = Thoát trò chơi
session-failed = Không thể khởi động trò chơi
session-failed-close = OK
hint-menu = Menu
replay-seek = Tua
replay-controls = Điều khiển
replay-key-space = Space
replay-stop = Dừng xem
replay-missing-rom = Thư viện của bạn thiếu một trò chơi cần thiết.
hint-setting = Đổi một thiết lập
lobby-is-ready = Sẵn sàng
lobby-not-ready = Chưa sẵn sàng
lobby-code-label = Mã liên kết
lobby-send-code = Gửi mã cho đối thủ.
lobby-copy = Sao chép
lobby-copied = Đã sao chép
lobby-match = Trận đấu
lobby-link = Kết nối
lobby-not-connected = Chưa kết nối
lobby-on = Bật
lobby-off = Tắt
hint-drop = Thả
hint-place = Đặt
hint-replace = Thay thế
hint-regular = Regular
hint-tag = Tag
hint-reorder = Di chuyển
hint-remove = Gỡ bỏ
hint-pick-up = Nhấc lên
hint-put-in = Đưa vào
hint-take = Lấy
hint-add = Thêm
edit-navi = Navi
edit-search = Tìm kiếm…
edit-card-installed = Đã gắn
edit-card-needs = Cần { $mb }MB
edit-library = Thư viện
edit-cards = Thẻ
edit-not-legal = Bản dựng này vi phạm luật của trò chơi.
edit-other-versions = Hiện chip của phiên bản khác
edit-cant-save = Không thể lưu: { $problem }
edit-save-anyway-title = Bản dựng này vi phạm luật của trò chơi. Vẫn lưu?
edit-save-anyway-body = Trong trận đấu, đối thủ được báo rằng thiết lập của bạn không hợp lệ và có thể xem lý do.
edit-save-anyway = Vẫn lưu
edit-no-regular = Trò chơi này không có chip Regular.
edit-no-tag = Trò chơi này không có chip Tag.
edit-tag-not-regular = Chip Tag không thể là chip Regular.
edit-regular-not-tag = Chip Regular không thể là chip Tag.
edit-navicust-full = NaviCust đã đầy.
edit-folder-full = Folder đã đầy.
edit-add-chips = Thêm chip
edit-no-chips-found = Không tìm thấy chip.
edit-no-cards-found = Không tìm thấy thẻ.
edit-no-programs-found = Không tìm thấy chương trình.
edit-all = Tất cả
edit-part-doesnt-fit = Không vừa chỗ đó.
edit-not-saved = Không ghi được bản lưu: { $error }
edit-discard-title = Bỏ các thay đổi?
edit-discard = Bỏ
edit-keep-editing = Tiếp tục sửa
hint-switch = Bật/tắt
hint-count = Đếm
hint-type-count = Nhập số
hint-zero = Về 0
edit-slot = Ô
edit-effects = Hiệu ứng
edit-bugs = Lỗi
edit-slots = Ô
edit-empty = Trống
edit-up = Lên
edit-down = Xuống
edit-cost = Chi phí
edit-programs = Chương trình
edit-solid-parts = Mảnh đặc
edit-plus-parts = Mảnh cộng
edit-file = Tệp
edit-armor = Giáp
edit-style = Style
edit-style-off-color = Quá nhiều mảnh khác màu
edit-ex-code = Mã EX
edit-ex-code-none = Không có
edit-part-copies = Các bản khác của nó sẽ không vừa nếu nén như vậy.
navicust-bug = { $bug ->
    [movement] Lỗi di chuyển
    [hp] Lỗi HP
    [custom-hp] Lỗi HP màn hình Custom
    [panel] Lỗi ô
    [buster] Lỗi Buster
    [shot] Lỗi phát bắn nút B
    [gauge] Thanh Custom chậm
    [encounters] Gặp địch nhiều hơn
    [support] Không có Navi hỗ trợ
    [result] Chỉ nhận Zenny
    [auto-chips] Chip tự động được dùng
    [poison-step] Bước chân để lại ô độc
    [half-hp] HP giảm một nửa
   *[custom] Custom −{ $amount }
}
replays-chart-none = Không có biểu đồ HP cho bản phát lại này.
link-connection = Kết nối
link-jitter = Độ dao động
link-seat = Vị trí
link-round-trip = Khứ hồi
link-rollback = Độ sâu tua lại
link-speed = Tốc độ
