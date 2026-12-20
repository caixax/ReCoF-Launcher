# ReCoF Launcher, 简体中文。
#
# 初稿：此翻译尚未经过母语者校对。欢迎提交修正：
# https://github.com/caixax/ReCoF-Launcher
#
# 风格：句子简明，任何地方都不使用长破折号或半长破折号。

app-name = ReCoF Launcher
app-tagline = ReCoF 的安装与启动程序

## 到处都会出现的按钮和词语

button-next = 下一步
button-back = 上一步
button-cancel = 取消
button-close = 关闭
button-continue = 继续
button-ok = 确定
button-yes = 是
button-no = 否
button-browse = 浏览...
button-retry = 重试
button-copy = 复制
button-open-folder = 打开文件夹
button-finish = 完成
button-skip = 跳过
button-details = 详情
word-yes = 是
word-no = 否
word-unknown = 未知

## 首次启动：语言

firstrun-language-title = 选择语言
firstrun-language-help = 之后可以在设置中更改。
language-not-reviewed = 初稿，尚未经过母语者校对
language-not-reviewed-notice = 此翻译是初稿，尚未经过母语者校对。欢迎提交修正。

## 首次启动：这是什么

intro-1-title = ReCoF 是什么
intro-1-body = ReCoF 是 Cry of Fear 的改进版重新编译。本程序负责安装、更新并启动它。ReCoF 和本程序都是独立于游戏本体的项目。
intro-2-title = 你的 Steam 副本不会被改动
intro-2-body = 本程序读取你的 Steam 安装，并复制到你选定的文件夹。它绝不会在 Steam 文件夹内写入、删除或重命名任何内容，因此 Cry of Fear 仍和现在完全一样，你随时可以回去玩。
intro-3-title = 一份独立副本，以及你的进度
intro-3-body = 由于 ReCoF 运行在自己的副本里，它需要整个游戏大小的空间，约 { $size }。你的存档、设置和解锁内容可以在安装时从 Steam 副本带过来，也可以之后从菜单导入。反方向绝不会复制任何东西。

## 查找游戏

detect-title = 正在查找 Cry of Fear
detect-searching = 正在查找你的 Steam 安装...
detect-found = 在 { $path } 找到
detect-not-found = 没有找到 Cry of Fear
detect-not-found-help = 可能没有安装 Steam，或者游戏在本程序看不到的文件夹里。请选择包含 cof.exe 的文件夹。
detect-pick-folder = 选择游戏文件夹
detect-pick-folder-help = 包含 cof.exe 的文件夹
detect-library = Steam 库：{ $path }
detect-buildid-ok = 版本号 { $buildid }，正是 ReCoF 所针对的版本
detect-buildid-wrong = 这是版本号 { $found }。ReCoF 针对的是版本号 { $expected }。它可能无法正常运行，出现问题是预料之中的。
detect-buildid-unknown = 无法读取 Steam 版本号。手动选择文件夹时这是正常的。
detect-size = { $files } 个文件，{ $size }

## 文件的检查结果

detect-check-title = 正在检查游戏文件
detect-check-clean = 所有文件都与零售版 1.6a 一致。
detect-check-notices = 有些文件不是零售版 1.6a 附带的。这不会阻止安装：副本是你的，而且 ReCoF 本来就会替换这些文件。这里列出来只是让你知道自己在复制什么。
verdict-retail = 与零售版一致
verdict-patched = 零售版，已应用 4 GB 补丁
verdict-unknown = 本程序不认识的文件，SHA-256 { $sha256 }
verdict-missing = 缺失
detect-unexpected-title = 游戏文件夹中多出的程序
detect-unexpected-help = 零售版 Cry of Fear 并不附带这些。它们通常来自社区补丁。
detect-mods-title = 已知的修改

variant-cof-enhanced = Cry of Fear Enhanced 补丁安装的版本
mod-cof-enhanced = Cry of Fear Enhanced
mod-xash = 用 Xash3D 替换引擎
mod-xash-menu = Xash3D 菜单
mod-bunnymod-xt = Bunnymod XT

## 安装位置

install-title = 安装 ReCoF
install-destination = 安装到
install-destination-help = 一个 Steam 之外的新文件夹。ReCoF 需要游戏的完整副本。
install-size-line = 副本需要 { $size }。{ $volume } 上还有 { $available } 可用。
install-space-ok = 空间足够。
install-space-short = { $volume } 上空间不足，还差 { $missing }。
install-space-explain = 除了副本本身，本程序还会为最近几个版本和存档备份预留空间，这样你可以回退，更新也绝不会在没有退路的情况下开始。

dest-inside-steam = 该文件夹在 Steam 文件夹内。ReCoF 必须放在外面，这样 Steam 更新才永远不会覆盖它。
dest-inside-steamapps = 该文件夹在某个 Steam 库的 steamapps 内，那里的文件由 Steam 管理。请另选位置。
dest-protected = 该文件夹需要管理员权限，不适合放游戏。请在你自己的文件里另选位置。
dest-is-vanilla = 那是游戏的 Steam 副本。ReCoF 要装在单独的文件夹里。
dest-drive-root = 那是驱动器的根目录。请在其中选择一个文件夹。
dest-not-empty = 该文件夹里已有 { $entries } 个其他文件。请选择空文件夹或新建一个。
dest-unusable = 该路径无法使用。

## 安装过程

install-copying = 正在复制游戏：{ $current }
install-copying-counted = 正在复制游戏，{ $done } / { $total }
install-applying = 正在应用 ReCoF { $version }
install-finishing = 正在收尾
install-done = ReCoF { $version } 已安装。
install-cancel-confirm = 要停止安装吗？目前已复制的内容都会被删除。你的 Steam 副本不受影响。
install-cancelled = 安装已取消，没有留下任何半成品。
install-offer-import = 从 Steam 副本带来我的存档、设置和解锁内容
install-offer-shortcuts = 在桌面创建快捷方式
install-release-title = 将要安装的内容
install-release-version = ReCoF { $version }
install-release-download = 从 GitHub 下载，并在复制任何文件之前校验其签名。
install-release-stored = 已下载并校验。
install-release-file = 来自 { $name }
install-release-file-help = 复制任何文件之前，会先校验 zip 旁边的签名清单。
install-release-file-clear = 改用已发布的版本
install-release-checking = 正在查找最新版本
install-release-offline = 无法连接 GitHub。请重试，或从文件安装。
install-release-try-beta = 稳定通道上还没有发布任何内容。测试者可以切换到测试版通道。

## 主界面

home-play = 开始 ReCoF
home-play-vanilla = 开始原版
home-join = 加入服务器
join-title = 加入服务器
join-help = 启动 ReCoF 并加入服务器。地址请向服务器的主人索取；面向 ReCoF 玩家的服务器需要 ReCoF 0.2.3 或更新版本。
join-address = 服务器地址（IP 或域名，端口不是 27015 时请加上端口）
join-invalid = 这不是服务器地址。
join-button = 加入
home-update-to = 更新到 { $version }
home-play-without-update = 不更新直接开始
home-launcher-update-short = 启动程序 { $version } 可用
home-no-install = 尚未安装 ReCoF
home-install-now = 安装 ReCoF
home-checking = 正在检查更新...
home-up-to-date = 已是最新
home-update-available = ReCoF { $version } 已发布
home-launcher-update-available = 本程序有新版本：{ $version }
home-offline = 无法连接 GitHub。没有网络本程序照样可用。

## 启动游戏

launch-steam-not-running = Steam 没有在运行
launch-steam-not-running-help = Cry of Fear 运行时需要 Steam。请先启动 Steam。
launch-open-steam = 打开 Steam
launch-start-anyway = 仍然启动
launch-sac = Windows 智能应用控制已开启。
launch-sac-help = 它会阻止未签名的程序，而 ReCoF 的文件尚未签名，因此游戏会以错误 0xc0e90002 停止。要玩 ReCoF，请在 Windows 安全中心的“应用和浏览器控制”中关闭它。在某些 Windows 版本中，关闭后只能通过重置 Windows 才能重新开启。
launch-open-sac = 打开智能应用控制
launch-starting = 正在启动 ReCoF...
launch-failed = 无法启动 ReCoF。
launch-already-running = ReCoF 已经在运行。

launch-options-title = 启动选项
launch-resolution = 分辨率
launch-resolution-default = 由游戏决定
launch-windowed = 窗口模式
launch-widescreen = 宽屏
launch-3dmenu = 3D 菜单
launch-3dmenu-help = 零售版启动时关闭 3D 菜单。打开后会使用原始的动画菜单。
launch-extra-args = 额外参数
launch-extra-args-help = 原样传给 cof.exe。如果不清楚自己需要什么，请留空。
launch-preview = 命令行

launch-cvars-title = ReCoF 选项
launch-cvars-none = 这个版本的 ReCoF 没有自己的选项。
launch-cvars-from-release = 它们来自你已安装的 ReCoF 版本。
launch-cvars-defaults = 恢复默认值
options-title = 选项
options-section-display = 显示
options-section-advanced = 高级
options-group-other = 其他
options-group-gameplay = 玩法
options-group-movement = 移动
options-group-hud = 界面
options-group-input = 输入
options-group-performance = 性能
options-group-spray = 喷漆
options-group-crosshair = 准星
options-group-viewmodel = 武器模型
options-group-startup = 启动

## 更新

update-title = 更新
update-available-title = ReCoF { $version } 已发布
update-installed-version = 你当前是 { $version }
update-changelog = 更新内容
update-no-changelog = 这个版本没有说明。
update-install = 立即更新
update-later = 稍后
update-skip-version = 跳过此版本
update-launcher-ready = 启动程序 { $version } 已就绪
update-restart-now = 立即重启
update-downloading = 正在下载 { $name }
update-verifying = 正在校验签名和哈希
update-extracting = 正在解压
update-applying = 正在应用更新
update-done = 已更新到 ReCoF { $version }。
update-backup-first = 先备份你的存档
update-launcher-first = 这个 ReCoF 版本需要 { $needed } 或更新的启动程序。请先更新启动程序。
update-launcher-title = 启动程序更新
update-launcher-restart = 启动程序将重启以完成更新。
update-from-file = 从文件安装
update-from-file-help = 选择一个发行版 zip 包。它的签名清单必须放在同一目录。
changelog-note = 注意
changelog-tip = 提示
changelog-important = 重要
changelog-warning = 警告
changelog-caution = 小心

channel-title = 发行通道
channel-stable = 稳定版
channel-beta = 测试版
channel-beta-help = 测试通道包含预发行版本。请预料到会有问题，并保留你的备份。

## 回退

rollback-title = 回到较早的版本
rollback-none = 没有保留任何较早的版本。
rollback-to = 回到 { $version }
rollback-offer-backup = 恢复那次更新之前备份的存档
rollback-done = 已恢复到 ReCoF { $version }。

## 维护

maintain-title = 维护
maintain-verify = 校验并修复
maintain-verify-help = 按清单计算每个 ReCoF 文件的哈希，并重写所有不匹配的文件。
maintain-backup = 备份存档
maintain-restore = 恢复存档
maintain-import = 从 Steam 副本导入进度
maintain-move = 移动安装位置
maintain-uninstall = 卸载
maintain-shortcuts = 快捷方式
maintain-logs = 日志

verify-running = 正在校验 { $done } / { $total }
verify-intact = 所有文件都匹配。
verify-broken = 有 { $count } 个文件不匹配。
verify-repair = 修复它们
verify-repaired = 已重写 { $count } 个文件。
verify-cannot-repair = 这些文件所属的版本已不在版本库中。请重新安装或更新来修复。

## 存档备份

backup-title = 存档备份
backup-what = 备份内容：游戏存档、设置、解锁内容和你的配置文件。
backup-create = 立即备份
backup-created = 已备份到 { $name }
backup-none = 还没有任何备份。
backup-list-entry = { $when }，{ $size }
backup-restore-confirm = 要恢复 { $name } 吗？你 ReCoF 副本里的存档会被替换。
backup-restored = 备份已恢复。
backup-verify-failed = 备份写入后无法重新读取，因此不可信。没有改动任何东西。
backup-auto = 在更新到 { $version } 之前自动创建

## 从 Steam 副本导入

import-title = 导入进度
import-explain = 把你的存档、设置和解锁内容从 Steam 安装复制到 ReCoF 副本。不会向 Steam 安装写入任何东西，也绝不会反方向复制。
import-nothing-found = Steam 副本里没有可导入的存档。
import-overwrite-title = 这会替换你已有的文件
import-overwrite-body = ReCoF 副本中的 { $count } 个文件将被替换。之前会先做一次备份。
import-done = 已导入 { $count } 个文件。

## 移动

move-title = 移动安装位置
move-to = 移动到
move-running = 正在移动
move-done = 安装位置现在是 { $path }。
move-same-volume = 在同一驱动器上这是瞬间完成的。

## 卸载

uninstall-title = 卸载 ReCoF
uninstall-explain = 这会删除 ReCoF 副本和保存的版本。你的 Steam 安装不受影响。
uninstall-export-first = 先导出我的存档
uninstall-keep-backups = 保留我的存档备份
uninstall-confirm = 要删除 { $path } 吗？
uninstall-done = ReCoF 已删除。

## 快捷方式

shortcut-desktop = 桌面快捷方式
shortcut-start-menu = 开始菜单快捷方式
shortcut-steam = 把 ReCoF 作为非 Steam 游戏添加到 Steam
shortcut-steam-help = 这是本程序唯一会写到自己文件夹之外的操作。Steam 必须关闭，而且之前会先保存一份 shortcuts.vdf 的副本。
shortcut-steam-needs-steam-closed = 请先关闭 Steam。Steam 退出时会重写该文件，从而撤销这次改动。
shortcut-steam-added = ReCoF 已添加到 Steam。重启 Steam 即可看到。
shortcut-created = 快捷方式已创建。

## 报告问题

bug-title = 报告问题
bug-explain = 这里会收集版本号、上次校验的结果、你的系统信息和日志的最后几行。请通读一遍，删掉你不想分享的内容，然后本程序会在浏览器里打开一份预先填好的报告。
bug-never-sends = 不会向任何地方发送任何东西。本程序只是打开你的浏览器。
bug-collecting = 正在收集信息
bug-open-issue = 在浏览器中打开报告
bug-copied = 已复制到剪贴板。

## 设置

settings-title = 设置
settings-language = 语言
settings-check-updates = 启动时检查更新
settings-keep-versions = 为回退保留的版本数
settings-open-logs = 打开日志文件夹
settings-about = 关于

## 操作中断后的恢复

recovery-rolled-back = 一次中断的操作已被撤销。安装回到了开始之前的状态。
recovery-rolled-forward = 一次中断的操作已完成。安装现在是版本 { $version }。

## 错误

err-io = 无法读取或写入文件：{ $path }
err-not-supported = 此系统上不支持该功能。
err-registry = 无法读取 Windows 注册表项 { $key }。
err-platform-api = { $api } 调用失败。
err-no-game-exe = { $path } 中没有 cof.exe，因此它不是 Cry of Fear 的文件夹。
err-no-game-dir = { $path } 中没有 cryoffear 文件夹，因此它不是 Cry of Fear 的文件夹。
err-journal = 一次安装操作未能完成。不会留下半成品：本程序会在下次启动时完成或撤销它。
err-interrupted = 操作已停止。

err-no-trusted-keys = 本程序的这个构建没有签名密钥，因此无法校验任何发行版。没有安装任何东西。
err-bad-signature = 这个发行版的签名对不上。没有安装任何东西。请重新下载，如果仍然失败，请报告。
err-bad-manifest = 这个发行版对自身的描述不被本程序接受。没有安装任何东西。
err-launcher-too-old = 这个发行版需要更新的启动程序。请先更新启动程序。
err-wrong-build = 这个发行版是针对另一个 Cry of Fear 版本构建的。
err-hash-mismatch = 下载的文件与预期不符。没有安装任何东西。

err-network = 无法连接 GitHub。请检查网络后重试。
err-github = GitHub 返回了错误：{ $detail }
err-rate-limited = GitHub 正在限制此连接的请求频率。请过几分钟再试。
err-no-release = 这个通道上还没有发布任何版本。
err-command-line-too-long = 命令行将有 { $length } 个字符，而游戏最多只接受 { $limit } 个。请缩短额外参数。
err-declined = 未获得管理员权限，因此没有做任何更改。
err-path-too-broad = { $path } 范围太大，不能排除。

## 设置，分页

settings-tab-look = 外观
settings-tab-language = 语言
settings-tab-updates = 更新
settings-tab-behaviour = 行为
settings-tab-about = 关于

## 外观

look-title = 外观
look-show-hero = 使用背景图片
look-hero-dim = 背景压暗的程度
look-hero-dim-help = 压到上面的文字仍然看得清为止。
look-grain = 胶片颗粒
look-command-line = 在主界面显示命令行

look-artwork-title = 你自己的图片
look-artwork-help = 本程序不附带任何游戏图片。把你自己的放进这个文件夹就会使用：hero.png 作背景，logo.png 作标题，icon.png 作窗口图标。它们只留在这台机器上，绝不会进入任何发行版。
look-open-theme = 打开图片文件夹
look-reload-art = 重新载入图片
look-using-art = 正在使用你的图片：{ $pieces }
look-no-art = 没有找到图片，所以由程序自己绘制。

## 行为

behaviour-minimize = 游戏启动时最小化本程序
behaviour-close = 游戏启动时关闭本程序
behaviour-close-help = 优先于最小化。

## Windows 安全中心

defender-title = Windows 安全中心
defender-why = ReCoF 和本程序尚未签名，因此杀毒软件可能会误拦截或删除它们的文件。
defender-offer = 本程序可以把以下项目加入 Windows 安全中心的排除项，这样 Microsoft Defender 就不会处理它们：
defender-admin = Windows 会请求管理员权限。
defender-add = 添加排除项
defender-not-now = 以后再说
defender-never = 不再询问
defender-waiting = 正在等待 Windows...
defender-done = Windows 安全中心将不再处理本程序和 ReCoF。
defender-failed = 无法添加排除项。详细信息见日志。
defender-checking = 正在查找文件夹...
defender-settings-help = 重新把本程序和 ReCoF 的文件夹加入 Windows 安全中心的排除项，例如在 Microsoft Defender 拦截或删除了某个文件之后。
defender-settings-ask = 本程序启动时提示此项

## 关于

about-what = ReCoF Launcher 负责安装、更新并启动 ReCoF，也就是 Cry of Fear 的改进版重新编译。它把你的 Steam 安装复制到你选定的文件夹，绝不会写入 Steam 的那一份。
about-made-by = 由 { $author } 制作，ReCoF 本身也是他做的。
about-version = 启动程序 { $version }
about-licence = MIT 许可。源码在 { $url }。
about-recof = ReCoF 在 { $url }。
about-font = 标题使用 Archivo Black 排版，采用 SIL Open Font License 1.1 许可。
about-not-affiliated = 与 Team Psykskallar 无关。Cry of Fear 归其作者所有；本程序只是从你自己的副本安装一份重新编译。

## 图片来源

look-credits-title = 图片来源
look-credits-none = 这批图片没有附带来源说明。
look-credits-help = 图片不属于本启动程序。它们来自 ReCoF 的发行版，版权归制作者所有。
look-forget-art = 移除图片
nav-home = 主页
nav-options = 启动选项
nav-maintain = 维护
nav-bug = 报告问题
nav-settings = 设置
nav-folder = 打开安装文件夹
home-more = 更多
home-stat-last-played = 上次游玩
home-stat-playtime = 总游玩时间
home-stat-version = 已安装版本
home-link-github = GitHub 上的 ReCoF
home-link-website = ReCoF 网站
home-link-discord = ReCoF Discord 服务器
home-played-never = 从未
home-played-today = 今天
home-played-yesterday = 昨天
home-played-days = { $days } 天前
home-playtime-none = 暂无
home-playtime-minutes = { $minutes } 分钟
home-playtime-hours = { $hours } 小时 { $minutes } 分钟
updates-check-title = 检查更新
updates-check-now = 立即检查
nav-achievements = 成就
home-stat-achievements = 成就
achievements-title = 成就
achievements-account = Steam 账户
achievements-verified = 已验证
achievements-modified = 文件已被修改
achievements-modified-help = 此文件在游戏之外被修改过，因此其中的成就不计入。
achievements-unverified = 未验证
achievements-unverified-help = 本程序的这个构建无法校验该文件，因此按文件内容显示。
achievements-none-yet = 还没有成就
achievements-no-list = 此版本的 ReCoF 没有成就。
achievements-filter-all = 全部
achievements-filter-unlocked = 已解锁
achievements-filter-locked = 未解锁
achievements-filter-empty = 这里没有可显示的内容。
achievements-hidden = 隐藏成就
achievements-unlocked-on = 解锁于 { $date }
achievements-difficulty-1 = 简单
achievements-difficulty-2 = 普通
achievements-difficulty-3 = 困难
achievements-difficulty-4 = 噩梦
achievements-coop = 合作
achievements-coop-help = 在合作游戏中获得

## The redesigned main screen and launch options
home-ready = 准备就绪
home-running = ReCoF 正在运行
launch-options-help = 游戏的启动方式：显示、ReCoF 的选项和额外参数。
## Linux: Proton

options-section-proton = Proton
launch-proton = Proton 版本
launch-proton-auto = 自动（{ $name }）
launch-proton-recommended = 推荐
launch-proton-help = 在 Linux 上，ReCoF 通过 Proton 运行，这是 Steam 为 Windows 游戏提供的免费兼容层。推荐使用 Proton 11.0。启动器总是让 Proton 加载 ReCoF 自带的 opengl32.dll，手电筒和动态光照需要它。
launch-proton-refresh = 重新查找
launch-no-proton = 没有安装任何 Proton 版本。请用 Steam 安装 Proton 11.0（免费），然后重试。
launch-no-runtime = 此 Proton 版本需要一个未安装的 Steam Linux Runtime。请用 Steam 安装它，然后重试。
launch-install-with-steam = 用 Steam 安装
launch-proton-log = 写入 Proton 日志
launch-proton-log-help = Proton 会把 steam-223710.log 写入 { $path }。报告错误时有用，其他时候请保持关闭。
launch-discord-bridge = 通过 Proton 显示 Discord 状态
launch-discord-bridge-help = 在你的 Discord 状态中显示 ReCoF。只有 GE-Proton 和 Proton-CachyOS 带有所需的桥接。
launch-proton-env = 额外环境变量
launch-proton-env-help = 以空格分隔的 键=值 对，会加入游戏的环境。用于测试。

## The classic main screen
home-group-recof = ReCoF
home-channel = 发行通道
home-updates = 更新
home-changes-title = { $version } 的更新内容
home-changes-none = 启动器连接到 GitHub 后会显示更新说明。

## Custom campaigns
nav-campaigns = 战役
campaigns-title = 自定义战役
campaigns-subtitle = 玩家制作的战役。每个战役都放在 cryoffear/custom 中自己的文件夹里，绝不会与游戏文件混在一起。
campaigns-install = 从 zip 安装
campaigns-installing = 正在安装战役...
campaigns-open-folder = 打开战役文件夹
campaigns-refresh = 刷新
campaigns-reading = 正在读取战役...
campaigns-none = 还没有自定义战役。从战役的 zip 安装一个，或把它的文件夹放进 cryoffear/custom。
campaigns-loose = 在 cryoffear/maps 中（旧方式）：它的文件与游戏文件混在一起，因此需要手动删除
campaigns-game = 游戏自带
campaigns-no-manifest = 没有 .custom 文件：游戏不会列出它
campaigns-first-map = 第一张地图：{ $map }
campaigns-saves = 存档：{ $count }
campaigns-by = { $title }，作者 { $author }
campaigns-play = 开始游戏
campaigns-remove = 删除
campaigns-remove-question = 删除 custom/{ $name } 中的战役吗？它的文件夹会被删除；存档保留在 SAVE 文件夹中。
campaigns-installed = { $name } 已安装（{ $count } 个文件）。它在游戏的 Custom Campaign 列表中。
campaigns-removed = { $name } 已删除。它的存档保留在 SAVE 文件夹中。
campaigns-skipped = 上次安装时略过的文件（{ $count } 个，不是战役文件）：{ $files }
campaign-not-zip = { $name } 不是启动器能读取的 zip 文件。
campaign-no-maps = { $name } 中没有地图：没有 maps/*.custom 或 maps/*.bsp。
campaign-exists = custom/{ $name } 中已有一个战役。请先删除它再重新安装。
campaign-bad-folder = { $name } 不是 cryoffear/custom 中的战役文件夹。
