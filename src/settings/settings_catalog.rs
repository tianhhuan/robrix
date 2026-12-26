//! The categories of the settings screen and the settings in each category,
//! which we use to search for settings and to link to a category or setting.

use makepad_widgets::*;

use crate::{i18n::{self, ResolvedLanguage, tr, tr_for}, utils::MatchQuality};

/// The scheme and path that start every link to the settings screen, like `robrix://settings/appearance/theme`.
const SETTINGS_LINK_PREFIX: &str = "robrix://settings";

/// The categories that the settings screen groups its settings into, one after another,
/// which its sidebar lists like a table of contents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SettingsCategory {
    #[default]
    Account,
    Appearance,
    Messaging,
    Media,
    Notifications,
    Privacy,
    Rooms,
    Encryption,
    Wallet,
    About,
}

impl SettingsCategory {
    /// Every category, in the order they're shown in.
    pub const ALL: [SettingsCategory; 10] = [
        Self::Account,
        Self::Appearance,
        Self::Messaging,
        Self::Media,
        Self::Notifications,
        Self::Privacy,
        Self::Rooms,
        Self::Encryption,
        Self::Wallet,
        Self::About,
    ];

    /// Returns the categories that this build of Robrix shows, in the order they're shown in.
    pub fn available() -> impl Iterator<Item = SettingsCategory> {
        Self::ALL.into_iter().filter(|category| category.is_available())
    }

    /// Returns whether this build of Robrix shows this category.
    pub fn is_available(self) -> bool {
        self != Self::Wallet || cfg!(feature = "tsp")
    }

    /// The category's name, as shown above its settings and in the sidebar.
    pub fn title(self) -> &'static str {
        match self {
            Self::Account => tr("Account", "账户"),
            Self::Appearance => tr("Appearance", "外观"),
            Self::Messaging => tr("Messaging", "消息"),
            Self::Media => tr("Media", "媒体"),
            Self::Notifications => tr("Notifications", "通知"),
            Self::Privacy => tr("Privacy", "隐私"),
            Self::Rooms => tr("Rooms", "房间"),
            Self::Encryption => tr("Encryption", "加密"),
            Self::Wallet => tr("TSP Wallet", "TSP 钱包"),
            Self::About => tr("About", "关于"),
        }
    }

    /// The part of a link that names this category, like `appearance` in `robrix://settings/appearance`.
    pub fn path(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::Appearance => "appearance",
            Self::Messaging => "messaging",
            Self::Media => "media",
            Self::Notifications => "notifications",
            Self::Privacy => "privacy",
            Self::Rooms => "rooms",
            Self::Encryption => "encryption",
            Self::Wallet => "wallet",
            Self::About => "about",
        }
    }

    /// Returns the category with the given [`path`](Self::path), if this build of Robrix shows it.
    pub fn from_path(path: &str) -> Option<Self> {
        Self::available().find(|category| category.path().eq_ignore_ascii_case(path))
    }

    /// Other words that people might search for to find this setting.
    fn keywords(self) -> &'static str {
        match self {
            Self::Account => "profile user me 账户 个人资料 用户",
            Self::Appearance => "display look theme layout language 外观 显示 主题 语言 布局",
            Self::Messaging => "messages chat 消息 聊天",
            Self::Media => "images pictures photos 媒体 图片 照片",
            Self::Notifications => "alerts 通知 提醒",
            Self::Privacy => "隐私",
            Self::Rooms => "房间",
            Self::Encryption => "security e2ee keys 加密 安全 密钥",
            Self::Wallet => "tsp 钱包",
            Self::About => "version help support 关于 版本 帮助 支持",
        }
    }

    /// The ID of the view in the settings screen that holds this category's title and settings.
    pub fn view_id(self) -> LiveId {
        match self {
            Self::Account => live_id!(account_category),
            Self::Appearance => live_id!(appearance_category),
            Self::Messaging => live_id!(messaging_category),
            Self::Media => live_id!(media_category),
            Self::Notifications => live_id!(notifications_category),
            Self::Privacy => live_id!(privacy_category),
            Self::Rooms => live_id!(rooms_category),
            Self::Encryption => live_id!(encryption_category),
            Self::Wallet => live_id!(wallet_category),
            Self::About => live_id!(about_category),
        }
    }

    /// The ID of this category's button in the sidebar, which scrolls to the category.
    pub fn sidebar_button_id(self) -> LiveId {
        match self {
            Self::Account => live_id!(account_button),
            Self::Appearance => live_id!(appearance_button),
            Self::Messaging => live_id!(messaging_button),
            Self::Media => live_id!(media_button),
            Self::Notifications => live_id!(notifications_button),
            Self::Privacy => live_id!(privacy_button),
            Self::Rooms => live_id!(rooms_button),
            Self::Encryption => live_id!(encryption_button),
            Self::Wallet => live_id!(wallet_button),
            Self::About => live_id!(about_button),
        }
    }
}


/// Information about one setting, used to search for it and to show it to the user.
#[derive(Clone, Copy, Debug)]
pub struct SettingInfo {
    /// The category that this setting is in.
    pub category: SettingsCategory,
    /// The ID of the `SettingsItem` that holds this setting, which we scroll to and highlight.
    ///
    /// Closely related settings, like the buttons beside each other, can share one item.
    pub item_id: LiveId,
    /// The part of a link that names this setting, like `theme` in `robrix://settings/appearance/theme`.
    pub path: &'static str,
    /// The setting's name, as shown in search results.
    pub title: &'static str,
    /// The name of the group of settings that this one is in, which is shown above that group.
    pub group: &'static str,
    /// Other words that people might search for to find this setting.
    pub keywords: &'static str,
}

/// Defines [`SettingId`], with one variant for each setting in the given table.
macro_rules! define_settings {
    ($(
        $variant:ident => $category:ident, $item_id:ident, $path:literal, ($title_en:literal, $title_zh:literal), ($group_en:literal, $group_zh:literal), $keywords:literal;
    )*) => {
        /// The settings that can be searched for and linked to, one for each row in a settings category.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum SettingId {
            $( $variant, )*
        }

        impl SettingId {
            /// Every setting, in the order they're shown in.
            pub const ALL: &'static [SettingId] = &[ $( SettingId::$variant, )* ];

            /// Returns information about this setting in the active UI language.
            pub fn info(self) -> SettingInfo {
                self.info_for(i18n::active())
            }

            /// Returns information about this setting in the given language.
            pub fn info_for(self, lang: ResolvedLanguage) -> SettingInfo {
                match self {
                    $(
                        SettingId::$variant => SettingInfo {
                            category: SettingsCategory::$category,
                            item_id: live_id!($item_id),
                            path: $path,
                            title: tr_for(lang, $title_en, $title_zh),
                            group: tr_for(lang, $group_en, $group_zh),
                            keywords: $keywords,
                        },
                    )*
                }
            }
        }
    };
}

define_settings! {
    DeviceVerification => Account, device_verification_setting, "verification", ("Device verification", "设备验证"), ("", ""), "verify verified unverified device session encrypted messages cross signing 验证 设备 会话 交叉签名 未验证 已验证";
    Avatar => Account, avatar_setting, "avatar", ("Avatar", "头像"), ("Your Profile", "个人资料"), "profile picture photo image upload delete remove 头像 照片 图片 上传 删除 移除";
    DisplayName => Account, display_name_setting, "display-name", ("Display name", "显示名称"), ("Your Profile", "个人资料"), "name nickname username rename 名称 昵称 用户名 改名";
    UserId => Account, user_id_setting, "user-id", ("User ID", "用户 ID"), ("Your Profile", "个人资料"), "matrix id mxid username handle address copy 用户 账号 地址 复制";
    ManageAccount => Account, account_actions_setting, "manage-account", ("Manage account", "管理账户"), ("Account management", "账户管理"), "password email deactivate delete homeserver 管理 账户 账号 密码 邮箱 停用 注销 主服务器";
    LogOut => Account, account_actions_setting, "log-out", ("Log out", "退出登录"), ("Account management", "账户管理"), "logout sign out signout exit leave 退出 登出 注销 登录";
    DeleteAccount => Account, account_actions_setting, "delete-account", ("Delete account", "删除账户"), ("Account management", "账户管理"), "remove close deactivate erase homeserver 删除 账户 账号 停用 注销 关闭";

    Theme => Appearance, theme_setting, "theme", ("Theme", "主题"), ("Display", "显示"), "appearance dark mode light mode night color colour system 主题 外观 深色 浅色 夜间 配色 颜色 系统 模式";
    Language => Appearance, language_setting, "language", ("Language", "语言"), ("Display", "显示"), "language locale i18n chinese english translation 语言 中文 英文 简体 国际化 翻译";
    ViewMode => Appearance, view_mode_setting, "view-mode", ("View mode", "视图模式"), ("Display", "显示"), "force desktop mobile wide narrow layout tablet phone 视图 模式 桌面 移动 宽屏 窄屏 布局 平板 手机";
    UiZoom => Appearance, ui_zoom_setting, "zoom", ("UI zoom", "界面缩放"), ("Display", "显示"), "scale size bigger smaller larger font text size magnify 缩放 大小 放大 缩小 字体 比例 界面";
    SimplerTextRendering => Appearance, text_rendering_setting, "text-rendering", ("Simpler text rendering", "更简洁的文字渲染"), ("Display", "显示"), "font text blurry sharp faster performance older devices 文字 字体 渲染 模糊 清晰 性能 速度";
    ShowReadReceipts => Appearance, show_read_receipts_setting, "show-read-receipts", ("Show who has read a message", "显示消息已读人员"), ("Timeline", "消息时间线"), "read receipts seen avatars 已读 回执 头像";
    ShowTyping => Appearance, show_typing_notices_setting, "show-typing", ("Show when others are typing", "显示他人正在输入"), ("Timeline", "消息时间线"), "typing indicator notices notifications 正在输入 输入状态 提示";
    HideTopBar => Appearance, hide_header_on_scroll_setting, "hide-top-bar", ("Hide top bar while scrolling", "滚动时隐藏顶部栏"), ("Scrolling", "滚动"), "header auto hide autohide 顶部栏 标题栏 隐藏 自动隐藏 滚动";
    HideBottomBar => Appearance, hide_bottom_bars_on_scroll_setting, "hide-bottom-bar", ("Fully hide bottom bar while scrolling", "滚动时完全隐藏底部栏"), ("Scrolling", "滚动"), "tab bar navigation bar auto hide autohide 底部栏 导航栏 标签栏 隐藏 自动隐藏 滚动";
    MouseDragScrolling => Appearance, mouse_drag_scrolling_setting, "drag-to-scroll", ("Click and drag to scroll", "按住拖动滚动"), ("Scrolling", "滚动"), "mouse drag scrolling trackpad 鼠标 拖动 拖拽 滚动 触控板";

    SendShortcut => Messaging, send_shortcut_setting, "send-shortcut", ("Keyboard shortcut to send", "发送消息快捷键"), ("Sending", "发送"), "enter ctrl cmd command control shift new line newline keyboard send 快捷键 发送 回车 换行 键盘";
    DoubleTap => Messaging, double_tap_setting, "double-tap", ("Double-tap a message", "双击消息"), ("Gestures", "手势"), "double click react reaction quick reaction reply edit gesture thumbs up 双击 表情 回应 回复 编辑 手势 点赞";
    SwipeToReply => Messaging, swipe_setting, "swipe", ("Swipe to reply or edit", "滑动回复或编辑"), ("Gestures", "手势"), "swipe left gesture reply edit 滑动 左滑 手势 回复 编辑";
    SyncRecentEmoji => Messaging, sync_recent_emoji_setting, "sync-recent-emoji", ("Sync recent emoji", "同步最近使用的表情"), ("Emoji", "表情"), "emoji emojis recent reactions sync devices 同步 最近 表情 回应 设备";
    EnlargeEmoji => Messaging, enlarge_emoji_setting, "big-emoji", ("Make emoji-only messages bigger", "放大纯表情消息"), ("Emoji", "表情"), "emoji large big size jumbo 表情 放大 大图 大小";

    AutoShowMedia => Media, auto_show_media_setting, "auto-show-media", ("Automatically show media", "自动显示媒体"), ("Media within Messages", "消息中的媒体"), "images pictures photos videos gifs stickers custom emoji data usage fetch download public private rooms 自动 显示 媒体 图片 照片 视频 动图 贴纸 流量 下载 公开 私密";
    ThumbnailHeight => Media, thumbnail_height_setting, "thumbnail-height", ("Maximum height of thumbnails", "缩略图最大高度"), ("Media within Messages", "消息中的媒体"), "image size thumbnails previews height pixels small medium large custom 缩略图 高度 大小 预览 图片 像素";
    LinkPreviews => Media, link_preview_style_setting, "link-previews", ("Link previews", "链接预览"), ("Media within Messages", "消息中的媒体"), "url urls embeds cards links preview style compact large off 链接 预览 卡片 样式 紧凑";
    HideUserAvatars => Media, hide_user_avatars_setting, "hide-user-avatars", ("Hide user avatars", "隐藏用户头像"), ("Avatars", "头像"), "people profile pictures photos images 隐藏 用户 头像 图片";
    HideRoomAvatars => Media, hide_room_avatars_setting, "hide-room-avatars", ("Hide room avatars", "隐藏房间头像"), ("Avatars", "头像"), "pictures photos images 隐藏 房间 头像 图片";
    HideSpaceAvatars => Media, hide_space_avatars_setting, "hide-space-avatars", ("Hide space avatars", "隐藏空间头像"), ("Avatars", "头像"), "spaces pictures photos images 隐藏 空间 头像 图片";
    HideInviteAvatars => Media, hide_invite_avatars_setting, "hide-invite-avatars", ("Hide avatars in invites", "隐藏邀请中的头像"), ("Avatars", "头像"), "invites invitations pictures photos images 隐藏 邀请 头像 图片";

    ShowNotifications => Notifications, show_notifications_setting, "show-notifications", ("Show notifications", "显示通知"), ("This device", "此设备"), "notifications alerts system banners desktop push new messages 通知 提醒 系统 横幅 桌面 推送 新消息";
    NotificationContent => Notifications, notification_content_setting, "notification-content", ("Show message content in notifications", "在通知中显示消息内容"), ("This device", "此设备"), "notifications preview text privacy 通知 预览 内容 隐私";
    PushNotifications => Notifications, push_notifications_setting, "push", ("Push notifications", "推送通知"), ("This device", "此设备"), "push service provider background closed quit test unifiedpush ntfy firebase fcm apns 推送 通知 后台 服务 测试";
    DirectMessages => Notifications, direct_messages_setting, "direct-messages", ("Direct messages", "私聊消息"), ("Account default rules", "账户默认规则"), "dms people one-to-one chats notify notifications sound silent off 私聊 私信 一对一 通知 声音 静音 关闭";
    RoomMessages => Notifications, room_messages_setting, "room-messages", ("Room messages", "房间消息"), ("Account default rules", "账户默认规则"), "all messages rooms group chats notify notifications sound silent off 房间 群聊 所有消息 通知 声音 静音 关闭";
    BotMessages => Notifications, bot_messages_setting, "bot-messages", ("Bot messages", "机器人消息"), ("Account default rules", "账户默认规则"), "bots notices notify notifications off 机器人 通知 关闭";
    Mentions => Notifications, mentions_setting, "mentions", ("Mentions", "提及"), ("Account default rules", "账户默认规则"), "mention replies reply name notify notifications sound silent off 提及 @我 回复 通知 声音 静音 关闭";
    RoomMentions => Notifications, room_mentions_setting, "room-mentions", ("@room mentions", "@room 提及"), ("Account default rules", "账户默认规则"), "room everyone mention notify notifications sound silent off 房间 所有人 提及 通知 声音 静音 关闭";
    InviteNotifications => Notifications, invites_setting, "invites", ("Invites", "邀请"), ("Account default rules", "账户默认规则"), "invitations invite notify notifications sound silent off 邀请 通知 声音 静音 关闭";
    Calls => Notifications, calls_setting, "calls", ("Calls", "通话"), ("Account default rules", "账户默认规则"), "call ring video voice notify notifications sound silent off 通话 来电 视频 语音 响铃 通知 静音 关闭";
    RoomUpgrades => Notifications, room_upgrades_setting, "room-upgrades", ("Room upgrades", "房间升级"), ("Account default rules", "账户默认规则"), "upgraded replaced tombstone new room version notify notifications sound silent off 房间 升级 迁移 新版本 通知 静音 关闭";
    Keywords => Notifications, keywords_setting, "keywords", ("Keywords", "关键词"), ("Account default rules", "账户默认规则"), "keyword words highlight custom mention notify notifications sound silent off 关键词 高亮 自定义 提及 通知 声音 静音 关闭";

    ReadReceiptsPrivacy => Privacy, read_receipts_privacy_setting, "read-receipts", ("Send read receipts", "发送已读回执"), ("Your activity", "你的活动"), "read receipts seen private who can see 发送 已读 回执 隐私";
    SendTypingNotices => Privacy, send_typing_notices_setting, "send-typing", ("Let others see when you're typing", "让他人看到你正在输入"), ("Your activity", "你的活动"), "typing indicator notices send 正在输入 输入状态 发送 隐私";
    BlockedUsers => Privacy, blocked_users_setting, "blocked-users", ("Blocked users", "已屏蔽用户"), ("Blocked users", "已屏蔽用户"), "block unblock ignore ignored people spam 屏蔽 取消屏蔽 黑名单 忽略 垃圾消息 用户";

    ShowInvitesInUnreads => Rooms, show_invites_in_unreads_setting, "invites-in-unreads", ("Show invites under Unreads & Mentions", "在未读和提及中显示邀请"), ("Rooms list", "房间列表"), "filters filter invites unread mentions 筛选 邀请 未读 提及 房间列表";
    MarkAsRead => Rooms, mark_as_read_setting, "mark-as-read", ("Mark a room as read", "将房间标为已读"), ("Rooms list", "房间列表"), "read unread mark viewing manually 标记 已读 未读 手动";
    BackgroundLoading => Rooms, background_loading_setting, "background-loading", ("Load older messages in the background", "在后台加载历史消息"), ("Room history", "房间历史"), "back pagination history data unread count 后台 加载 历史 旧消息 流量 未读";
    RoomDirectories => Rooms, room_directories_setting, "room-directories", ("Room directories", "房间目录"), ("Room directories", "房间目录"), "servers search public rooms explore directory 房间 目录 服务器 搜索 公开房间 探索";

    MessageShields => Encryption, message_shields_setting, "message-shields", ("Show warning shields on messages", "在消息上显示警告盾牌"), ("Warnings", "警告"), "shield shields warnings unverified unencrypted authenticity security 盾牌 警告 未验证 未加密 安全 真实性";
    KeyBackup => Encryption, key_backup_setting, "key-backup", ("Key backup & recovery", "密钥备份与恢复"), ("Key backup & recovery", "密钥备份与恢复"), "recovery key backup secure storage passphrase restore history 密钥 备份 恢复 恢复密钥 安全存储 口令 密码 历史消息";
    ResetIdentity => Encryption, reset_identity_setting, "reset-identity", ("Reset encryption identity", "重置加密身份"), ("Encryption identity", "加密身份"), "reset cross signing identity keys lost recovery key 重置 加密 身份 交叉签名 密钥 丢失";

    WalletIdentity => Wallet, tsp_identity_setting, "identity", ("Active identity", "当前身份"), ("Identity", "身份"), "tsp did identity republish copy 当前 身份 重新发布 复制";
    Wallets => Wallet, tsp_wallets_setting, "wallets", ("Wallets", "钱包"), ("Wallets", "钱包"), "tsp wallet create import did 钱包 创建 导入";

    Version => About, version_setting, "version", ("Version info", "版本信息"), ("Version", "版本"), "version build sdk testflight copy 版本 构建 复制";
    PrivacyPolicy => About, privacy_policy_setting, "privacy-policy", ("Privacy policy", "隐私政策"), ("Privacy & legal", "隐私与法律"), "legal data 隐私 政策 法律 数据";
    TermsOfUse => About, privacy_policy_setting, "terms-of-use", ("Terms of use", "使用条款"), ("Privacy & legal", "隐私与法律"), "legal terms conditions rules service 使用 条款 法律 服务 规则";
    ProjectLinks => About, project_links_setting, "project", ("Homepage, source code and issues", "主页、源代码与问题反馈"), ("Project & support", "项目与支持"), "homepage website github source code report issue bug feedback help support 主页 网站 源码 源代码 反馈 问题 帮助 支持";
    ClearCache => About, clear_cache_setting, "clear-cache", ("Clear cache and reload", "清除缓存并重新加载"), ("Troubleshooting", "故障排查"), "cache reset reload troubleshoot problems fix broken 清除 缓存 重置 重新加载 重载 故障 修复";
}

impl SettingId {
    /// Returns the setting with the given [`path`](SettingInfo::path), preferring one in the given category.
    fn from_path(path: &str, category: Option<SettingsCategory>) -> Option<Self> {
        let mut matches = Self::ALL.iter().copied()
            .filter(|setting| setting.info().category.is_available() && setting.info().path.eq_ignore_ascii_case(path));
        let first = matches.next()?;
        Some(
            std::iter::once(first).chain(matches)
                .find(|setting| Some(setting.info().category) == category)
                .unwrap_or(first)
        )
    }
}


/// A category of the settings screen, or one setting in a category, to show to the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTarget {
    Category(SettingsCategory),
    Setting(SettingId),
}

impl SettingsTarget {
    /// Returns the category that this target is (or is in).
    pub fn category(self) -> SettingsCategory {
        match self {
            Self::Category(category) => category,
            Self::Setting(setting) => setting.info().category,
        }
    }

    /// Returns a link to this category or setting, like `robrix://settings/appearance/theme`.
    pub fn link(self) -> String {
        match self {
            Self::Category(category) => format!("{SETTINGS_LINK_PREFIX}/{}", category.path()),
            Self::Setting(setting) => {
                let info = setting.info();
                format!("{SETTINGS_LINK_PREFIX}/{}/{}", info.category.path(), info.path)
            }
        }
    }
}

/// If the given URL links to the settings screen, returns the category or setting that it links to.
///
/// Returns `None` if this isn't a link to the settings screen at all,
/// or `Some(None)` if it links to the settings screen but not to any known category or setting,
/// like `robrix://settings`.
///
/// A link names a category and then optionally a setting in that category,
/// like `robrix://settings/appearance` or `robrix://settings/appearance/theme`.
pub fn parse_settings_link(url: &str) -> Option<Option<SettingsTarget>> {
    let prefix = url.get(..SETTINGS_LINK_PREFIX.len())?;
    if !prefix.eq_ignore_ascii_case(SETTINGS_LINK_PREFIX) {
        return None;
    }
    let rest = &url[SETTINGS_LINK_PREFIX.len()..];
    // Ignore any query or fragment.
    let path = rest.split(['?', '#']).next().unwrap_or_default();
    // This must be the end of the prefix's last path segment, not something like `robrix://settingsfoo`.
    if !path.is_empty() && !path.starts_with('/') {
        return None;
    }
    let mut segments = path.split('/').filter(|segment| !segment.is_empty());
    let category_path = segments.next();
    let setting_path = segments.next();

    let category = category_path.and_then(SettingsCategory::from_path);
    let setting = setting_path.and_then(|path| SettingId::from_path(path, category));
    Some(match (category, setting) {
        (_, Some(setting)) => Some(SettingsTarget::Setting(setting)),
        (Some(category), None) => Some(SettingsTarget::Category(category)),
        (None, None) => None,
    })
}


/// One result of searching the settings, ordered from the best to the worst match.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SearchResult {
    pub target: SettingsTarget,
    score: f32,
}

/// Words too common to help find a setting, which we ignore unless the query is nothing but these.
const STOP_WORDS: &[&str] = &[
    "a", "an", "and", "are", "can", "do", "for", "how", "i", "in", "is", "it",
    "me", "my", "of", "on", "or", "the", "to", "what", "when", "where", "with",
];

/// How much a match in a category or setting's title counts, versus a match in its other words.
const TITLE_WEIGHT: f32 = 1.0;
const OTHER_WEIGHT: f32 = 0.7;

/// Searches the available categories and settings for the given query, returning the matches from best to worst.
///
/// Every word in the query must match a word in a category or setting's title or its other searchable words,
/// either exactly, as the start of a word, inside a longer word, or with a typo or two.
///
/// `is_shown` says whether a setting is shown at all: some depend on the platform or the device's state.
pub fn search(query: &str, is_shown: impl Fn(SettingId) -> bool) -> Vec<SearchResult> {
    let mut query_words = words(query);
    if query_words.iter().any(|word| !STOP_WORDS.contains(&word.as_str())) {
        query_words.retain(|word| !STOP_WORDS.contains(&word.as_str()));
    }
    if query_words.is_empty() {
        return Vec::new();
    }
    let query_text = query_words.join(" ");

    let mut results = Vec::new();
    for category in SettingsCategory::available() {
        let fields = [(category.title(), TITLE_WEIGHT), (category.keywords(), OTHER_WEIGHT)];
        // A category only counts if the query clearly names it, not if it's merely a typo away from it.
        if let Some(score) = score(&query_words, &query_text, &fields)
            && score >= 0.5
        {
            // A category that the query names is a better result than any one setting in it.
            results.push(SearchResult { target: SettingsTarget::Category(category), score: score + 0.25 });
        }
    }
    for &setting in SettingId::ALL {
        let info = setting.info();
        if !info.category.is_available() || !is_shown(setting) {
            continue;
        }
        let fields = [
            (info.title, TITLE_WEIGHT),
            (info.group, OTHER_WEIGHT),
            (info.category.title(), OTHER_WEIGHT),
            (info.keywords, OTHER_WEIGHT),
        ];
        if let Some(score) = score(&query_words, &query_text, &fields) {
            results.push(SearchResult { target: SettingsTarget::Setting(setting), score });
        }
    }
    // A stable sort keeps equally good matches in the order they're shown in.
    results.sort_by(|a, b| b.score.total_cmp(&a.score));
    results
}

/// Returns how well the given query words match the given fields (texts and how much each counts),
/// or `None` if any query word doesn't match.
fn score(query_words: &[String], query_text: &str, fields: &[(&str, f32)]) -> Option<f32> {
    let field_words: Vec<(String, f32)> = fields.iter()
        .flat_map(|(text, weight)| words(text).into_iter().map(move |word| (word, *weight)))
        .collect();

    let mut total = 0.0;
    for query_word in query_words {
        let best = field_words.iter()
            .map(|(word, weight)| word_match_score(query_word, word) * weight)
            .fold(0.0_f32, f32::max);
        if best == 0.0 {
            return None;
        }
        total += best;
    }
    let mut score = total / query_words.len() as f32;
    // Favor titles that start with what was typed, like "Theme" for "the" or "Hide user avatars" for "hide u".
    if let Some((title, _)) = fields.first()
        && words(title).join(" ").starts_with(query_text)
    {
        score += 0.5;
    }
    Some(score)
}

/// Returns how well one query word matches one word of a category or setting, from 0 (not at all) to 1 (exactly).
fn word_match_score(query: &str, word: &str) -> f32 {
    match MatchQuality::of(word, query) {
        MatchQuality::Exact => return 1.0,
        MatchQuality::Prefix => return 0.9,
        // A short query inside a longer word, like "at" in "theme", is more likely a coincidence than what they meant.
        MatchQuality::Substring if query.chars().count() >= 3 => return 0.6,
        _ => {}
    }
    let query: Vec<char> = query.chars().collect();
    let word: Vec<char> = word.chars().collect();
    let allowed_typos = match query.len() {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    };
    if allowed_typos > 0 && prefix_edit_distance(&query, &word) <= allowed_typos {
        return 0.5;
    }
    if query.len() >= 3 && query.first() == word.first() && is_subsequence(&query, &word) {
        return 0.3;
    }
    0.0
}

/// Returns the fewest single-character edits (inserting, deleting or changing a character,
/// or swapping two neighboring ones) that turn `query` into the start of `word`.
fn prefix_edit_distance(query: &[char], word: &[char]) -> usize {
    // Each row holds the distances from the first `i` query characters to each start of `word`.
    let mut row_before_last = vec![0; word.len() + 1];
    let mut last_row: Vec<usize> = (0..=word.len()).collect();
    let mut row = vec![0; word.len() + 1];
    for i in 1..=query.len() {
        row[0] = i;
        for j in 1..=word.len() {
            let change_cost = usize::from(query[i - 1] != word[j - 1]);
            let mut distance = (last_row[j] + 1)
                .min(row[j - 1] + 1)
                .min(last_row[j - 1] + change_cost);
            if i > 1 && j > 1 && query[i - 1] == word[j - 2] && query[i - 2] == word[j - 1] {
                distance = distance.min(row_before_last[j - 2] + 1);
            }
            row[j] = distance;
        }
        std::mem::swap(&mut row_before_last, &mut last_row);
        std::mem::swap(&mut last_row, &mut row);
    }
    last_row.into_iter().min().unwrap_or(query.len())
}

/// Returns whether all of `query`'s characters appear in `word` in the same order.
fn is_subsequence(query: &[char], word: &[char]) -> bool {
    let mut word_chars = word.iter();
    query.iter().all(|query_char| word_chars.any(|word_char| word_char == query_char))
}

/// Splits the given text into lowercase words, dropping apostrophes and splitting at any other punctuation.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
        .map(|word| word.chars().filter(|c| *c != '\'' && *c != '’').flat_map(char::to_lowercase).collect::<String>())
        .filter(|word| !word.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_info_is_localized() {
        let lang_en = SettingId::Language.info_for(ResolvedLanguage::English);
        assert_eq!(lang_en.title, "Language");
        assert_eq!(lang_en.group, "Display");

        let lang_zh = SettingId::Language.info_for(ResolvedLanguage::SimplifiedChinese);
        assert_eq!(lang_zh.title, "语言");
        assert_eq!(lang_zh.group, "显示");

        let theme_zh = SettingId::Theme.info_for(ResolvedLanguage::SimplifiedChinese);
        assert_eq!(theme_zh.title, "主题");
        assert_eq!(theme_zh.group, "显示");

        let backup_zh = SettingId::KeyBackup.info_for(ResolvedLanguage::SimplifiedChinese);
        assert_eq!(backup_zh.title, "密钥备份与恢复");
        assert_eq!(backup_zh.group, "密钥备份与恢复");
    }

    #[test]
    fn search_supports_chinese_keywords() {
        let results = search("语言", |_| true);
        assert!(results.iter().any(|r| r.target == SettingsTarget::Setting(SettingId::Language)));

        let results = search("主题", |_| true);
        assert!(results.iter().any(|r| r.target == SettingsTarget::Setting(SettingId::Theme)));

        let results = search("通知", |_| true);
        assert!(results.iter().any(|r| r.target == SettingsTarget::Setting(SettingId::ShowNotifications)));

        let results = search("密钥", |_| true);
        assert!(results.iter().any(|r| r.target == SettingsTarget::Setting(SettingId::KeyBackup)));

        let results = search("缓存", |_| true);
        assert!(results.iter().any(|r| r.target == SettingsTarget::Setting(SettingId::ClearCache)));
    }
}
