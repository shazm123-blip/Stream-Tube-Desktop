//! Lightweight runtime localization (English and Simplified Chinese).
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    ZhCn,
}

/// Parses a POSIX / BCP-47 locale tag into a supported UI language.
pub fn parse_locale(tag: &str) -> Option<Lang> {
    let base = tag.trim().split('.').next().unwrap_or("").split('@').next().unwrap_or("");
    if base.is_empty() {
        return None;
    }
    let lower = base.to_ascii_lowercase().replace('_', "-");
    if matches!(lower.as_str(), "zh" | "zh-cn" | "zh-sg" | "zh-hans") || lower.starts_with("zh-hans-") || lower.starts_with("zh-cn-") {
        return Some(Lang::ZhCn);
    }
    if lower.starts_with("en") || lower == "c" || lower == "posix" {
        return Some(Lang::En);
    }
    None
}

/// System UI language detected once at startup.
pub fn detect_system_lang() -> Lang {
    static SYS: OnceLock<Lang> = OnceLock::new();
    *SYS.get_or_init(|| {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(var) {
                if let Some(l) = parse_locale(&val) {
                    return l;
                }
            }
        }
        #[cfg(target_os = "macos")]
        {
            if let Ok(out) = std::process::Command::new("defaults").args(["read", "-g", "AppleLocale"]).output() {
                if out.status.success() {
                    let s = String::from_utf8_lossy(&out.stdout);
                    if let Some(l) = parse_locale(&s) {
                        return l;
                    }
                }
            }
            if let Ok(out) = std::process::Command::new("defaults").args(["read", "-g", "AppleLanguages"]).output() {
                if out.status.success() {
                    let s = String::from_utf8_lossy(&out.stdout);
                    if let Some(first) = s.lines().find_map(|line| line.trim().trim_matches(|c| c == '"' || c == ',' || c == '(' || c == ')').strip_prefix("").filter(|x| !x.is_empty())) {
                        if let Some(l) = parse_locale(first) {
                            return l;
                        }
                    }
                }
            }
        }
        Lang::En
    })
}

pub fn current_lang() -> Lang {
    match crate::store::settings_snapshot().ui_language.as_str() {
        "zh-CN" | "zh-cn" | "zh" => Lang::ZhCn,
        "en" => Lang::En,
        _ => detect_system_lang(),
    }
}

pub fn is_zh() -> bool {
    current_lang() == Lang::ZhCn
}

/// Inline translation helper.
pub fn tr(en: &'static str, zh: &'static str) -> &'static str {
    if is_zh() { zh } else { en }
}

/// Translates a known English UI string into Simplified Chinese when active.
pub fn t<'a>(en: &'a str) -> &'a str {
    if !is_zh() {
        return en;
    }
    match en {
        // ── Navigation / routes / sidebar ──
        "Home" => "首页",
        "Shorts" => "短视频",
        "Subscriptions" => "订阅",
        "Channels" => "频道",
        "History" => "历史记录",
        "Playlists" => "播放列表",
        "Playlist" => "播放列表",
        "Channel" => "频道",
        "Watch" => "观看",
        "Video" => "视频",
        "Settings" => "设置",
        "Downloads" => "下载",
        "You" => "我的",
        "Explore" => "探索",
        "Manage" => "管理",
        "Show fewer" => "收起",
        "Remove" => "移除",
        "Search or paste a YouTube link" => "搜索或粘贴 YouTube 链接",

        // ── Explore categories ──
        "Music" => "音乐",
        "Gaming" => "游戏",
        "News" => "新闻",
        "Sports" => "体育",
        "Live" => "直播",
        "Fashion & Beauty" => "时尚与美妆",
        "Learning" => "学习",

        // ── Built-in playlists ──
        "Watch later" => "稍后观看",
        "Favorites" => "收藏夹",

        // ── Account / sign-in / dialogs ──
        "Sign in" => "登录",
        "Sign out" => "退出登录",
        "Switch account" => "切换账号",
        "Your channel" => "你的频道",
        "Sync subscriptions" => "同步订阅",
        "Subscriptions are up to date" => "订阅列表已是最新",
        "Channel handle unknown" => "无法获取频道标识",
        "Could not open your channel" => "无法打开你的频道",
        "Signed out" => "已退出登录",
        "Browser sign-in disconnected" => "已断开浏览器登录",
        "Sign in to YouTube" => "登录 YouTube",
        "Connect your YouTube history" => "同步你的 YouTube 观看记录",
        "Use a cookies.txt file instead" => "改用 cookies.txt 文件",
        "Use cookies" => "选择 cookies 文件",
        "Cancel" => "取消",
        "Create" => "创建",
        "Try again" => "重试",
        "Retry" => "重试",
        "Waiting for sign-in…" => "等待登录中…",
        "1. On any device, go to" => "1. 在任意设备上打开",
        "2. Enter this code and pick your account" => "2. 输入下方代码并选择你的账号",
        "Waiting for approval…" => "等待授权确认…",
        "Copy code & open" => "复制代码并打开",
        "Getting a code…" => "正在获取验证代码…",
        "The code expired. Try again." => "验证代码已过期，请重试。",
        "Videos you watch in Stream Tube then show in your YouTube history, and your phone and TV resume them where you stopped. The window uses its own empty profile, which is deleted afterwards." => "在 Stream Tube 中观看的视频会同步到你的 YouTube 历史记录，手机和电视端可接着上次进度继续播放。登录窗口使用独立的临时配置，完成后会自动删除。",
        "Save video to…" => "保存视频到…",
        "Create new playlist" => "新建播放列表",
        "New playlist" => "新建播放列表",
        "Playlist name" => "播放列表名称",
        "Saved" => "已保存",
        "Opened in a new tab" => "已在新标签页中打开",
        "No update available" => "暂无可用更新",
        "Pre-release" => "预览版",
        "New version" => "发现新版本",
        "WHAT'S NEW" => "更新内容",
        "Installing…" => "正在安装…",
        "Downloading…" => "正在下载…",
        "Stream Tube restarts by itself when it's done." => "完成后 Stream Tube 将自动重启。",
        "Skip this version" => "跳过此版本",
        "Later" => "稍后提醒",
        "Update now" => "立即更新",
        "Download" => "下载",

        // ── Common / cards / states ──
        "Something went wrong" => "出错了",
        "Link copied to clipboard" => "链接已复制到剪贴板",
        "Link copied" => "已复制链接",
        "Copy all text" => "复制全部文本",
        "Loading…" => "加载中…",
        "Nothing here yet" => "暂无内容",
        "LIVE" => "直播中",
        "UPCOMING" => "即将开播",
        "SHORTS" => "短视频",
        "Open in new tab" => "在新标签页中打开",
        "Add to queue" => "添加到播放队列",
        "Added to queue" => "已添加到播放队列",
        "Save to Watch later" => "保存到“稍后观看”",
        "Saved to Watch later" => "已保存到“稍后观看”",
        "Save to playlist…" => "保存到播放列表…",
        "Open in external player" => "用外部播放器打开",
        "Copy link" => "复制链接",
        "Open on YouTube" => "在 YouTube 中打开",
        "Don't recommend channel" => "不推荐此频道",
        "Channel blocked. Manage in Settings → Content filters" => "已屏蔽该频道，可在「设置 → 内容过滤」中管理",
        "Remove from history" => "从历史记录中移除",
        "Couldn't update the subscription on your YouTube account" => "无法在你的 YouTube 账号中更新订阅状态",
        "Couldn't update the rating on your YouTube account" => "无法在你的 YouTube 账号中更新评价",
        "Subscribed" => "已订阅",
        "Subscribe" => "订阅",
        "View full playlist" => "查看完整播放列表",

        // ── Home / Subscriptions / Channels ──
        "All" => "全部",
        "For you" => "为你推荐",
        "Popular" => "热门",
        "No subscriptions yet" => "暂无订阅频道",
        "Import subscriptions" => "导入订阅",
        "All channels" => "全部频道",
        "Videos" => "视频",
        "Refreshing…" => "正在刷新…",
        "Watched hidden" => "已隐藏已看",
        "Hide watched" => "隐藏已看",
        "Refresh" => "刷新",
        "No videos" => "暂无视频",
        "Today" => "今天",
        "Yesterday" => "昨天",
        "This week" => "本周",
        "This month" => "本月",
        "Older" => "更早",
        "Filter channels" => "筛选频道",
        "New profile" => "新建分组",
        "Profile name (e.g. Music, Tech)" => "分组名称（例如：音乐、科技）",
        "Delete profile" => "删除分组",
        "Delete profile?" => "确认删除此分组？",
        "Channels stay subscribed." => "频道本身仍会保持订阅。",
        "Delete" => "删除",
        "In profile" => "在此分组",
        "Unsubscribe" => "取消订阅",

        // ── Search ──
        "Movies" => "电影",
        "Filters" => "筛选",
        "Filters •" => "筛选 •",
        "Upload date" => "上传日期",
        "Last hour" => "过去 1 小时",
        "This year" => "今年",
        "Type" => "类型",
        "Movie" => "电影",
        "Duration" => "时长",
        "Under 4 minutes" => "4 分钟以内",
        "4 - 20 minutes" => "4 - 20 分钟",
        "Over 20 minutes" => "20 分钟以上",
        "FEATURES" => "特性",
        "4K" => "4K",
        "HD" => "高清",
        "Subtitles/CC" => "字幕 / CC",
        "Creative Commons" => "知识共享",
        "HDR" => "HDR",
        "Sort by" => "排序方式",
        "Relevance" => "相关性",
        "View count" => "观看次数",
        "Rating" => "评分",
        "No results found" => "未找到相关结果",
        "Try different keywords or remove filters" => "请尝试其他关键词或移除筛选条件",

        // ── Channel page ──
        "Search channel" => "搜索频道内容",
        "Copy channel link" => "复制频道链接",
        "Unblock channel" => "取消屏蔽频道",
        "Block channel (hide everywhere)" => "屏蔽频道（在所有页面隐藏）",
        "Reset remembered speed" => "重置记忆的倍速",
        "This channel has no content here" => "该频道此处暂无内容",

        // ── History & Library & Playlist ──
        "Search history" => "搜索历史记录",
        "Sign in to see your YouTube watch history" => "登录后即可查看你的 YouTube 观看记录",
        "Could not load your YouTube history" => "无法加载你的 YouTube 观看记录",
        "Your YouTube watch history is empty" => "你的 YouTube 观看记录为空",
        "No matches" => "没有匹配项",
        "Removed from watch history" => "已从观看记录中移除",
        "No searches yet" => "暂无搜索记录",
        "Searches made in this app show here" => "你在应用内的搜索记录会显示在这里",
        "YouTube history" => "YouTube 记录",
        "On this device" => "本机记录",
        "Watched" => "已观看",
        "Searches" => "搜索记录",
        "Your watch history is empty" => "你的观看记录为空",
        "Clear all watch history" => "清空全部观看记录",
        "Clear watch history?" => "清空观看记录？",
        "All watch history on this device and resume positions will be deleted." => "本机上的所有观看记录和播放进度都将被删除。",
        "Clear" => "清空",
        "Pause watch history" => "暂停记录观看历史",
        "Turn on watch history" => "开启观看历史记录",
        "Clear search history" => "清空搜索历史",
        "Search history cleared" => "搜索历史已清空",
        "Watch history cleared" => "观看记录已清空",
        "Local • Private" => "本地 • 私密",
        "View all" => "查看全部",
        "No playlists on your account yet" => "你的账号下暂无播放列表",
        "Your YouTube playlists" => "你的 YouTube 播放列表",
        "On this computer" => "本地播放列表",
        "Saved playlists" => "收藏的播放列表",
        "Search in playlist" => "在播放列表中搜索",
        "Removed from library" => "已从媒体库移除",
        "Saved to library" => "已保存到媒体库",
        "Rename playlist" => "重命名播放列表",
        "Name" => "名称",
        "Delete playlist?" => "删除播放列表？",
        "This cannot be undone." => "此操作无法撤销。",
        "Play all" => "全部播放",
        "Shuffle" => "随机播放",
        "No videos in this playlist yet" => "此播放列表中暂无视频",
        "Default" => "默认",
        "Title" => "标题",
        "Longest" => "最长",
        "Shortest" => "最短",
        "No videos match" => "没有匹配的视频",

        // ── Watch & Shorts ──
        "Like" => "赞",
        "Dislike" => "踩",
        "Share" => "分享",
        "Save" => "保存",
        "Full" => "完整播放",
        "Chapters" => "章节",
        "Show less" => "收起",
        "...more" => "…展开",
        "Pinned" => "已置顶",
        "Show more replies" => "显示更多回复",
        "Comments are turned off." => "评论区已关闭。",
        "Comments" => "评论",
        "Top" => "最热",
        "Timed" => "时间轴评论",
        "Newest" => "最新",
        "Queue" => "播放队列",
        "Up next" => "接下来播放",
        "Autoplay" => "自动连播",
        "No comments yet." => "暂无评论。",
        "Show more comments" => "显示更多评论",
        "No Shorts found" => "未找到短视频",
        "Live chat" => "直播聊天",
        "Chat…" => "发条聊天消息…",
        "Sign in to chat" => "登录后参与聊天",
        "Loading chat…" => "正在加载聊天…",
        "Chat has ended" => "聊天已结束",
        "Could not load chat, retrying…" => "无法加载聊天，正在重试…",

        // ── Downloads ──
        "No downloads yet" => "暂无下载任务",
        "Waiting…" => "等待中…",
        "Queued" => "排队中",
        "Starting…" => "准备中…",
        "File missing" => "文件不存在",
        "Cancelled" => "已取消",
        "Clear list" => "清空列表",
        "Change folder" => "更改目录",
        "Save downloads here" => "将下载保存到此文件夹",
        "Open folder" => "打开文件夹",
        "Open downloads page" => "打开下载管理页",
        "Show in folder" => "在文件夹中显示",
        "Delete file" => "删除文件",
        "Remove from list" => "从列表中移除",
        "Open" => "打开",
        "Download cancelled" => "已取消下载",
        "Higher quality downloads use yt-dlp" => "高清下载需要使用 yt-dlp",
        "Download 360p" => "下载 360p",
        "Videos above 360p need FFmpeg to join video and audio" => "超过 360p 的视频需要 FFmpeg 来合并音视频流",
        "Opening in your video player…" => "正在用外部播放器打开…",
        "Deleted from disk" => "已从磁盘删除",
        "File not found (moved or deleted)" => "找不到文件（可能已被移动或删除）",
        "Downloading FFmpeg…" => "正在下载 FFmpeg…",
        "FFmpeg is ready" => "FFmpeg 已就绪",
        "Downloading yt-dlp…" => "正在下载 yt-dlp…",
        "yt-dlp is ready" => "yt-dlp 已就绪",
        "Install FFmpeg on macOS with: brew install ffmpeg" => "在 macOS 上请使用 Homebrew 安装 FFmpeg：brew install ffmpeg",
        "yt-dlp (all qualities, SponsorBlock chapters)" => "yt-dlp（支持所有清晰度与 SponsorBlock 章节标记）",
        "built-in (combined 360p/720p or audio only — install yt-dlp for more)" => "内置下载器（仅支持 360p/720p 单文件或纯音频 — 安装 yt-dlp 可解锁全部清晰度）",

        // ── Player view & controller ──
        "Normal" => "正常",
        "Audio only" => "仅音频",
        "Loop: on" => "循环播放：开",
        "Loop: off" => "循环播放：关",
        "Copy video URL" => "复制视频链接",
        "Copy video URL at current time" => "复制当前时间点链接",
        "Screenshot" => "截图",
        "Hide stats for nerds" => "隐藏详细统计信息",
        "Stats for nerds" => "详细统计信息",
        "Play / pause" => "播放 / 暂停",
        "Jump to highlight" => "跳至精彩片段",
        "Auto" => "自动",
        "Off" => "关闭",
        "On" => "开启",
        "Quality" => "画质",
        "Playback speed" => "播放速度",
        "Audio track" => "音轨",
        "Audio only (background)" => "仅音频（后台播放）",
        "Ambient mode" => "环境光效",
        "Annotations" => "视频注解",
        "Loop" => "循环播放",
        "Unskip" => "撤销跳过",
        "Upvote" => "赞同",
        "Downvote" => "踩",
        "Thanks for voting" => "感谢你的投票",
        "Screenshot unavailable" => "当前无法截图",
        "No stream found for this video" => "未找到该视频的可播放流",
        "Video ID" => "视频 ID",
        "Resolution" => "分辨率",
        "Frames" => "帧数",
        "Video codec" => "视频编码",
        "Hardware decoding" => "硬件解码",
        "Color" => "色彩空间",
        "Audio codec" => "音频编码",
        "Bitrate" => "码率",
        "Buffer health" => "缓冲时长",
        "Connection speed" => "连接速度",
        "Buffered data" => "已缓冲数据",
        "Volume" => "音量",
        "Speed" => "倍速",
        "A/V sync" => "音画同步",
        "Position" => "当前位置",

        // ── Settings sections ──
        "General" => "常规",
        "Player" => "播放器",
        "Premium features" => "增强功能",
        "Tweaks" => "行为微调",
        "SponsorBlock & DeArrow" => "SponsorBlock 与 DeArrow",
        "Content filters" => "内容过滤",
        "Privacy" => "隐私",
        "Backend & network" => "后端与网络",
        "Import / export" => "导入 / 导出",
        "About" => "关于",
        "Search settings" => "搜索设置",

        // ── Settings: General ──
        "YouTube account" => "YouTube 账号",
        "Personal recommendations, subscriptions, likes and history" => "获取个性化推荐、订阅动态、点赞及观看历史",
        "YouTube watch history" => "YouTube 观看记录同步",
        "Disconnect" => "断开连接",
        "Connect" => "连接",
        "Sign in through your browser so videos you watch here show in your YouTube history and resume on your phone" => "通过浏览器登录，让此处观看的视频同步到 YouTube 历史记录并在手机上继续播放",
        "Theme" => "主题",
        "Dark" => "深色",
        "Light" => "浅色",
        "System" => "跟随系统",
        "Accent color" => "强调色",
        "Switches, highlights, progress and the seek bar" => "用于开关、高亮、进度条和播放进度滑块",
        "Start page" => "启动页",
        "Interface size" => "界面缩放",
        "Always show scrollbars" => "始终显示滚动条",
        "Otherwise they appear when the pointer is over a page. Drag one, or click its track, to scroll" => "关闭时仅在鼠标悬停页面时显示。可拖动滑块或点击轨道滚动",
        "Density" => "布局密度",
        "Compact" => "紧凑",
        "Comfortable" => "宽松",
        "Thumbnail corners" => "封面圆角",
        "Square" => "直角",
        "Small" => "小",
        "Rounded" => "圆角",
        "Large" => "大",
        "Grid columns" => "网格列数",
        "Play videos on hover" => "悬停预览视频",
        "Muted preview when the pointer rests on a thumbnail" => "指针悬停在视频封面上时静音预览",
        "Interface language" => "界面语言",
        "Menus, buttons and settings text" => "菜单、按钮及设置界面显示语言",
        "Follow system" => "跟随系统",
        "Region" => "内容地区",
        "Trending, Explore and search results" => "影响热门、探索与搜索结果地区",
        "Language" => "YouTube 内容语言",
        "Titles, dates and YouTube's text" => "影响视频标题、日期及 YouTube 接口返回语言",

        // ── Settings: Player ──
        "Default quality" => "默认画质",
        "Maximum resolution to start videos at" => "视频起播时的最高分辨率上限",
        "Preferred codec" => "首选视频编码",
        "Default speed" => "默认倍速",
        "Remember speed per channel" => "按频道记忆播放倍速",
        "Autoplay next video" => "自动播放下一个视频",
        "Resume where you left off" => "记住播放进度（断点续播）",
        "Loop videos by default" => "默认循环播放视频",
        "Audio only mode" => "默认仅音频模式",
        "Takes effect after restart" => "重启应用后生效",
        "Captions on by default" => "默认开启字幕",
        "Caption language" => "字幕语言",
        "Preferred subtitle track" => "优先选择的字幕轨道",
        "Caption size" => "字幕大小",
        "Medium" => "中",
        "Extra large" => "特大",
        "Caption font" => "字幕字体",
        "Sans-serif" => "无衬线",
        "Serif" => "衬线",
        "Monospace" => "等宽",
        "Casual" => "手写体",
        "Caption color" => "字幕颜色",
        "Caption opacity" => "字幕不透明度",
        "Caption background" => "字幕背景",
        "Background color" => "背景颜色",
        "Background opacity" => "背景不透明度",
        "Character edge" => "文字描边",
        "Around the text when there's no background" => "无字幕背景时应用于文字边缘",
        "Outline and shadow" => "描边与阴影",
        "Outline" => "描边",
        "Drop shadow" => "投影",
        "None" => "无",
        "Preview" => "效果预览",
        "Captions look like this" => "字幕效果预览示例",
        "Hide controls after" => "控制栏自动隐藏时间",
        "Seek bar preview thumbnails" => "进度条预览缩略图",
        "Arrow key seek step" => "方向键快进/快退步长",
        "External player" => "外部播放器",
        "Leave empty to use VLC or mpv when installed, or your default player. Or enter the path to another player" => "留空则自动使用已安装的 VLC / IINA / mpv 或系统默认播放器，也可填入自定义播放器路径",
        "White" => "白色",
        "Yellow" => "黄色",
        "Green" => "绿色",
        "Cyan" => "青色",
        "Blue" => "蓝色",
        "Magenta" => "品红",
        "Red" => "红色",
        "Black" => "黑色",

        // ── Settings: Premium & Tweaks ──
        "These are built into Stream Tube, so they work without YouTube Premium and without signing in." => "以下功能由 Stream Tube 原生内置，无需 YouTube Premium 会员或登录即可使用。",
        "Background play" => "后台播放",
        "Keep playing when the window is minimized (off: pause, resume on restore)" => "窗口最小化时保持播放（关闭后最小化将暂停，恢复时继续）",
        "Most replayed graph" => "高能进度曲线",
        "Heat line above the seek bar" => "在进度条上方显示视频热度曲线",
        "Jump ahead" => "跳至高能片段",
        "Button to skip to the most replayed part" => "显示按钮以快速跳到最多人重播的片段",
        "Enhanced bitrate" => "高码率增强",
        "Picks the highest-bitrate stream YouTube offers for the chosen quality" => "在所选画质下优先选择 YouTube 提供的最高码率流",
        "Soft glow of the video's colors around the player" => "在播放器周围呈现与画面色调呼应的柔和光晕",
        "Notes and links on older videos, restored from the Annotations Restored archive" => "从 Annotations Restored 存档恢复旧视频中的注释与链接",
        "Force original audio" => "强制使用原声音轨",
        "Play the original language instead of auto-dubbed tracks" => "优先播放视频原始语言，而非 YouTube 自动配音音轨",
        "Shorts: play next automatically" => "短视频自动播放下一条",
        "Move to the next Short when one ends" => "当前短视频播放结束时自动切换下一条",
        "Open Shorts in the regular player" => "在常规播放器中打开短视频",
        "Remember last quality" => "记忆上次选择的画质",
        "Use the quality you picked last as the default" => "将上次手动切换的画质作为默认画质",
        "Double-click for fullscreen" => "双击画面切换全屏",
        "Exit fullscreen when a video ends" => "视频播放结束时退出全屏",
        "Controls shade" => "控制栏渐变遮罩",
        "Gradient behind the player controls" => "播放器底部控制栏后方的背景渐变强度",
        "Strong" => "较深",

        // ── Settings: SponsorBlock ──
        "Enable SponsorBlock" => "启用 SponsorBlock",
        "Show skip notifications" => "显示跳过通知",
        "With an “Unskip” button" => "跳过片段时附带“撤销跳过”按钮",
        "Minimum segment duration (seconds)" => "最短片段时长（秒）",
        "Server" => "服务器地址",
        "Private user ID" => "私有用户 ID",
        "Paste the ID from the SponsorBlock extension or another app, or generate one. Keep it secret." => "粘贴来自 SponsorBlock 插件或其他应用的私有 ID，或点击生成。请妥善保管勿泄露。",
        "Paste your private user ID" => "粘贴你的私有用户 ID",
        "Copy" => "复制",
        "Private ID copied" => "已复制私有 ID",
        "Generate" => "生成",
        "New SponsorBlock ID created" => "已生成新的 SponsorBlock ID",
        "Auto skip" => "自动跳过",
        "Ask" => "询问跳过",
        "Show in seek bar" => "在进度条标注",
        "DeArrow titles" => "DeArrow 标题优化",
        "DeArrow thumbnails" => "DeArrow 封面替换",
        "Return YouTube Dislike" => "显示点踩数 (RYD)",
        "Your SponsorBlock stats" => "你的 SponsorBlock 贡献统计",
        "Loading your stats…" => "正在加载统计数据…",
        "Your contributions" => "你的贡献",
        "segments submitted" => "提交片段数",
        "skips by others" => "帮助他人跳过",
        "of people's time saved" => "累计为他人节省",
        "reputation" => "信誉分",
        "No submissions yet for this ID. Segments you submit will count here." => "该 ID 尚无提交记录，你提交的片段将会统计在此。",

        // ── Settings: Content filters & Subscriptions & Privacy ──
        "Hide Shorts" => "隐藏短视频 (Shorts)",
        "Hide live streams" => "隐藏直播",
        "Hide upcoming / premieres" => "隐藏即将开播 / 首映",
        "Hide comments" => "隐藏评论区",
        "Hide related videos" => "隐藏相关推荐",
        "Hide description" => "隐藏视频简介",
        "Hide view counts" => "隐藏观看次数",
        "Hide channel avatars" => "隐藏频道头像",
        "Hide chapters" => "隐藏视频章节",
        "Hide Explore / trending" => "隐藏探索 / 热门分类",
        "Hide watched videos in feeds" => "在动态列表中隐藏已观看视频",
        "Blocked keywords" => "屏蔽关键词",
        "Add a keyword and press Enter" => "输入关键词并按回车添加",
        "Blocked channels" => "已屏蔽频道",
        "Unblock" => "解除屏蔽",
        "Feed source" => "订阅动态来源",
        "RSS" => "RSS",
        "Include Shorts in feed" => "在订阅动态中包含短视频",
        "Extra request per channel" => "每个频道会增加一次额外请求",
        "Include live streams in feed" => "在订阅动态中包含直播",
        "Save watch history" => "保存观看历史",
        "Kept on this computer, and in your YouTube history when connected in General" => "保存在本机；如在「常规」中连接了网页登录，也会同步至 YouTube 历史记录",
        "Save search history" => "保存搜索历史",

        // ── Settings: Network & Downloads & Data & About ──
        "Playback client" => "播放客户端伪装",
        "Which YouTube app Stream Tube presents itself as to get video streams. Try another one if videos stop playing or fail to load." => "获取视频流时向 YouTube 宣称的客户端类型。若播放中断或加载失败，可尝试切换其他客户端。",
        "Auto (recommended)" => "自动（推荐）",
        "Display server" => "显示服务器",
        "On Wayland desktops, X11 runs through XWayland. Choose X11 if the window doesn't appear. Takes effect after restart" => "在 Wayland 桌面上 X11 将通过 XWayland 运行。若窗口无法显示请选择 X11，重启后生效",
        "yt-dlp path" => "yt-dlp 路径",
        "yt-dlp (from PATH)" => "yt-dlp（从 PATH 查找）",
        "yt-dlp not found — install it for downloads in all qualities and the fallback extractor" => "未检测到 yt-dlp — 安装后可下载所有画质并作为备用解析器",
        "Use IPv4 only" => "仅使用 IPv4",
        "Avoids YouTube's “confirm you're not a bot” check on flagged IPv6 networks" => "避免在受限 IPv6 网络下触发 YouTube 的人机验证墙",
        "Proxy" => "网络代理",
        "Restart required" => "需要重启生效",
        "e.g. socks5://127.0.0.1:9050 or http://host:port" => "例如 socks5://127.0.0.1:9050 或 http://host:port",
        "Update yt-dlp" => "更新 yt-dlp",
        "Update" => "更新",
        "yt-dlp not found" => "未找到 yt-dlp",
        "Download folder" => "下载目录",
        "Default format" => "默认下载格式",
        "Needed for downloads above 360p. Stream Tube can fetch it for you" => "下载高于 360p 的视频需要此组件，可由 Stream Tube 自动获取",
        "Installed. Joins the video and audio of downloads above 360p" => "已安装，用于合并超过 360p 视频的音视频流",
        "Needed to join video and audio above 360p. Stream Tube can fetch it for you" => "合并超过 360p 的音视频流需要 FFmpeg",
        "Import" => "导入",
        "Takeout, NewPipe, FreeTube, OPML or Stream Tube backup" => "支持 Google Takeout、NewPipe、FreeTube、OPML 或 Stream Tube 备份",
        "Choose file…" => "选择文件…",
        "Export full backup" => "导出完整备份",
        "Export subscriptions (NewPipe JSON)" => "导出订阅（NewPipe JSON）",
        "Export subscriptions (YouTube CSV)" => "导出订阅（YouTube CSV）",
        "Export subscriptions (OPML)" => "导出订阅（OPML）",
        "For RSS readers" => "适用于 RSS 阅读器",
        "Export…" => "导出…",
        "Video engine" => "视频引擎",
        "libmpv-2.dll not found" => "未找到 libmpv-2.dll",
        "libmpv not found (install with: brew install mpv)" => "未找到 libmpv（请运行 brew install mpv 安装）",
        "libmpv not found (install the libmpv package)" => "未找到 libmpv（请安装系统 libmpv 软件包）",
        "not installed" => "未安装",
        "Updates" => "检查更新",
        "Pre-releases included" => "包含预览版更新",
        "Checking…" => "正在检查…",
        "You have the latest version" => "当前已是最新版本",
        "Check for updates" => "检查更新",
        "Check for updates at startup" => "启动时自动检查更新",
        "Releases" => "发布页面",
        "Changelog and downloads on GitHub" => "在 GitHub 查看更新日志与安装包",
        "Automatic" => "自动",

        // ── Friendly errors ──
        "This page isn't available." => "该页面不可用。",
        "YouTube is rate limiting requests. Try again in a minute." => "YouTube 触发了请求频率限制，请稍后再试。",
        "Couldn't reach YouTube. Check your connection." => "无法连接到 YouTube，请检查网络或代理设置。",
        "This live stream has ended and its recording isn't available." => "该直播已结束，且回放不可用。",
        "This hasn't started yet." => "该视频或首映尚未开始。",
        "This video is for channel members only." => "该视频仅限频道会员观看。",
        "This video is private." => "该视频为私享视频。",
        "Browser sign-in" => "浏览器登录",
        "YouTube blocked anonymous playback from this network. Connect your YouTube account in Browser sign-in, or switch proxy node / playback client in Settings." => "当前网络/IP 触发了 YouTube 匿名播放人机验证。请使用「浏览器登录」连接账号，或在「设置」中切换代理节点 / 播放客户端后重试。",
        "No playable stream found" => "未找到可播放的视频流",
        "Getting video info…" => "正在获取视频信息…",
        "Leave blank to use system proxy (takes effect immediately)" => "留空将自动使用系统代理（修改后立即生效）",

        _ => en,
    }
}

pub fn sb_category(key: &str, fallback: &'static str) -> &'static str {
    if !is_zh() {
        return fallback;
    }
    match key {
        "sponsor" => "赞助广告",
        "selfpromo" => "无偿 / 自我推广",
        "interaction" => "互动提醒（点赞/订阅）",
        "intro" => "片头 / 过场动画",
        "outro" => "片尾 / 致谢画面",
        "preview" => "预告 / 回顾",
        "hook" => "开头问候 / 引言",
        "music_offtopic" => "音乐视频中的非音乐片段",
        "filler" => "无关闲聊 / 跑题内容",
        "poi_highlight" => "精彩高能片段",
        "exclusive_access" => "抢先体验 / 专属内容",
        _ => fallback,
    }
}

pub fn explore_category(en: &str) -> &str {
    if !is_zh() {
        return en;
    }
    t(match en {
        "Music" => "Music",
        "Gaming" => "Gaming",
        "News" => "News",
        "Sports" => "Sports",
        "Live" => "Live",
        "Fashion & Beauty" => "Fashion & Beauty",
        "Learning" => "Learning",
        _ => return en,
    })
}

pub fn channel_tab(title: &str) -> &str {
    if !is_zh() {
        return title;
    }
    match title {
        "Home" => "主页",
        "Videos" => "视频",
        "Shorts" => "短视频",
        "Live" => "直播",
        "Podcasts" => "播客",
        "Releases" => "专辑发行",
        "Playlists" => "播放列表",
        "Courses" => "课程",
        "Shows" => "节目",
        _ => title,
    }
}

pub fn builtin_playlist(name: &str) -> &str {
    if !is_zh() {
        return name;
    }
    match name {
        "Watch later" => "稍后观看",
        "Favorites" => "收藏夹",
        _ => name,
    }
}

pub fn download_format(key: &str, fallback: &'static str) -> &'static str {
    if !is_zh() {
        return fallback;
    }
    match key {
        "1080" => "1080p（推荐）",
        "best" => "最高画质（最高 4K，文件较大）",
        "720" => "最高 720p",
        "480" => "最高 480p",
        "audio" => "仅音频",
        _ => fallback,
    }
}

#[cfg(test)]
mod tests {
    use super::{Lang, parse_locale};

    #[test]
    fn parses_locales() {
        assert_eq!(parse_locale("zh_CN.UTF-8"), Some(Lang::ZhCn));
        assert_eq!(parse_locale("zh-CN"), Some(Lang::ZhCn));
        assert_eq!(parse_locale("zh-Hans"), Some(Lang::ZhCn));
        assert_eq!(parse_locale("zh"), Some(Lang::ZhCn));
        assert_eq!(parse_locale("en_US.UTF-8"), Some(Lang::En));
        assert_eq!(parse_locale("zh_TW.UTF-8"), None);
    }
}
