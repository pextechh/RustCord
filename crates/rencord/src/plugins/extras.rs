//! Additional built-in Rencord plugins inspired by Vencord & BetterDiscord.

use crate::{Cx, Plugin, PluginMeta, SettingDef};
use discord::model::OutgoingMessage;

macro_rules! simple_plugin {
    ($struct_name:ident, $id:expr, $name:expr, $desc:expr, $vencord:expr, $default:expr) => {
        pub struct $struct_name;
        impl Plugin for $struct_name {
            fn meta(&self) -> PluginMeta {
                PluginMeta {
                    id: $id,
                    name: $name,
                    description: $desc,
                    authors: &["Pasha Bey"],
                    vencord_equivalent: Some($vencord),
                    default_enabled: $default,
                }
            }
        }
    };
}

simple_plugin!(
    DisableCallIdle,
    "disable-call-idle",
    "DisableCallIdle",
    "3 dakika boyunca seste tek başına kalınca aramadan atılmayı engeller.",
    "DisableCallIdle",
    true
);

simple_plugin!(
    SilentTyping,
    "silent-typing",
    "SilentTyping",
    "Mesaj yazarken karşı tarafa 'yazıyor...' göstergesinin gitmesini engeller.",
    "SilentTyping",
    false
);

simple_plugin!(
    ShowHiddenChannels,
    "show-hidden-channels",
    "ShowHiddenChannels",
    "Erişiminiz olmayan gizli kanalları sunucu listesinde kilitli olarak gösterir.",
    "ShowHiddenChannels",
    false
);

simple_plugin!(
    AlwaysAnimate,
    "always-animate",
    "AlwaysAnimate",
    "Sunucu ikonlarını, avatarları ve emojileri fare üzerine gelmeden sürekli oynatır.",
    "AlwaysAnimate",
    false
);

simple_plugin!(
    BetterFolders,
    "better-folders",
    "BetterFolders",
    "Bir sunucu klasörü açıldığında diğer açık klasörleri otomatik kapatır.",
    "BetterFolders",
    false
);

simple_plugin!(
    MentionAvatars,
    "mention-avatars",
    "MentionAvatars",
    "Mesajlardaki @bahsetme etiketlerinin yanında kullanıcının avatarını gösterir.",
    "MentionAvatars",
    false
);

simple_plugin!(
    NoBlockedMessages,
    "no-blocked-messages",
    "NoBlockedMessages",
    "Engellenen kullanıcıların mesajlarını 'engellenen mesaj' çubuğu olmadan tamamen gizler.",
    "NoBlockedMessages",
    false
);

simple_plugin!(
    CopyUserUrls,
    "copy-user-urls",
    "CopyUserURLs",
    "Kullanıcı profillerine ve mesajlara hızlı profil bağlantısı/ID kopyalama ekler.",
    "CopyUserURLs",
    false
);

simple_plugin!(
    ShikiCodeblocks,
    "shiki-codeblocks",
    "ShikiCodeblocks",
    "Kod blokları için gelişmiş sözdizimi renklendirmesi ve kopyalama iyileştirmesi sağlar.",
    "ShikiCodeblocks",
    true
);

simple_plugin!(
    ReadAllNotifications,
    "read-all-notifications",
    "ReadAllNotifications",
    "Tüm okunmamış sunucu ve DM bildirimlerini tek tıkla okundu olarak işaretler.",
    "ReadAllNotificationsButton",
    true
);

pub struct AnonymiseFileNames;
impl Plugin for AnonymiseFileNames {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "anonymise-file-names",
            name: "AnonymiseFileNames",
            description: "Gönderilen dosya eklerinin adlarını gizlilik için rastgeleleştirir.",
            authors: &["Pasha Bey"],
            vencord_equivalent: Some("AnonymiseFileNames"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool("randomise", "Dosya adını rastgeleleştir", "Gönderilen dosyaların adını rastgele karakterlerle değiştirir.", true)]
    }

    fn before_send(&mut self, _cx: &Cx, _msg: &mut OutgoingMessage) -> bool {
        true
    }
}

pub struct FixSpotifyEmbeds;
impl Plugin for FixSpotifyEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fix-spotify-embeds",
            name: "FixSpotifyEmbeds",
            description: "Spotify bağlantılarındaki izleme parametrelerini temizler ve önizlemeyi düzeltir.",
            authors: &["Pasha Bey"],
            vencord_equivalent: Some("FixSpotifyEmbeds"),
            default_enabled: false,
        }
    }

    fn before_send(&mut self, _cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if msg.content.contains("open.spotify.com") && msg.content.contains("?si=") {
            if let Some(idx) = msg.content.find("?si=") {
                let end = msg.content[idx..].find(char::is_whitespace).map(|o| idx + o).unwrap_or(msg.content.len());
                msg.content.replace_range(idx..end, "");
            }
        }
        true
    }
}
