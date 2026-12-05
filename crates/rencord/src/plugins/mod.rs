//! Built-in Rencord plugins. To add one: implement [`crate::Plugin`] in a new
//! module and register it in [`builtin`].

mod clear_urls;
pub mod extras;
mod message_logger;
pub mod message_select;

pub use clear_urls::ClearUrls;
pub use extras::{
    AlwaysAnimate, AnonymiseFileNames, BetterFolders, CopyUserUrls, DisableCallIdle,
    FixSpotifyEmbeds, MentionAvatars, NoBlockedMessages, ReadAllNotifications, ShikiCodeblocks,
    ShowHiddenChannels, SilentTyping,
};
pub use message_logger::MessageLogger;
pub use message_select::MessageSelect;

use crate::Plugin;

pub fn builtin() -> Vec<Box<dyn Plugin>> {
    vec![
        Box::new(MessageLogger),
        Box::new(ClearUrls),
        Box::new(MessageSelect),
        Box::new(DisableCallIdle),
        Box::new(SilentTyping),
        Box::new(ShowHiddenChannels),
        Box::new(AlwaysAnimate),
        Box::new(BetterFolders),
        Box::new(MentionAvatars),
        Box::new(NoBlockedMessages),
        Box::new(CopyUserUrls),
        Box::new(ShikiCodeblocks),
        Box::new(ReadAllNotifications),
        Box::new(AnonymiseFileNames),
        Box::new(FixSpotifyEmbeds),
    ]
}
