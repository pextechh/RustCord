//! Settings → Experimental: RustCord features still being tried out, each
//! with its own switch. Spam Warnings starts on; the rest start off.

use crate::app::RustCord;
use crate::style::Theme;
use eframe::egui::{self, RichText, Ui};

impl RustCord {
    pub(super) fn experimental_tab(&mut self, ui: &mut Ui, t: &Theme) {
        super::settings::heading(ui, t, "Deneysel");
        ui.add(egui::Label::new(RichText::new("Hâlâ denenmekte olan RustCord özellikleri. Değişebilir, hatalı çalışabilir veya kaldırılabilir.").size(14.0).color(t.text_muted)).wrap());
        ui.add_space(24.0);

        let ex = self.prefs.experiments.clone();
        let mut changed = false;

        let desc = "Yaptığın şey kullanıcıya veya Discord'a spam ya da bot gibi göründüğünde seni uyarır: çok hızlı mesaj gönderme, aynı metni tekrar tekrar gönderme, kısa sürede çok sayıda arkadaşlık isteği, yeni DM veya sunucuya katılma, Discord API'sini yoğun kullanma ya da Discord'un \"çok fazla istek\" yanıtı. Discord bu örüntüler yüzünden hesapları askıya alır. Hiçbir şey bir yere gönderilmez; RustCord yalnızca kendi isteklerini izler.";
        if let Some(v) = super::settings::toggle_row(ui, t, "Spam Uyarıları", desc, ex.spam_warnings) {
            self.prefs.experiments.spam_warnings = v;
            changed = true;
        }

        let desc = "Kullanıcı adının üstünde, bilgisayarındaki (veya hangi cihazda çalıyorsa oradaki) Spotify'ı yöneten küçük bir oynatıcı: oynat/duraklat, sonraki/önceki, karıştır, tekrarla, arama çubuğu ve çalma listelerin. Müzik yine Spotify'da çalar. Discord hesabına bağlı Spotify (Ayarlar → Bağlantılar) ve Spotify'ın diğer uygulamalardan yönetmek için istediği Spotify Premium gerekir.";
        if let Some(v) = super::settings::toggle_row(ui, t, "Spotify Denetleyicisi", desc, ex.spotify_player) {
            self.prefs.experiments.spotify_player = v;
            self.spotify_panel = Default::default();
            changed = true;
        }

        let desc = "Hangi emojiyi gönderdiğini ve tepki verdiğini Discord'a bildirir, böylece Sık Kullanılanlar RustCord'da ve Discord uygulamalarında aynı olur (RustCord her zaman Discord'un listesini okur; bu ayrıca ona yazar). Son emojinden yarım dakika sonra, Discord uygulamasının gönderdiği gibi gönderilir.";
        if let Some(v) = super::settings::toggle_row(ui, t, "Sık Kullanılan emojileri eşitle", desc, ex.emoji_sync) {
            self.prefs.experiments.emoji_sync = v;
            changed = true;
        }

        let desc = "RustCord'un gönderdiği her isteği (Discord API'sine, Spotify'a ve resimler ile medya için) kaydeder ve RustCord'u kullanırken açık tutabileceğin bir pencerede canlı olarak listeler; son bir dakikada kaç istek gittiğini de gösterir. Yalnızca bellekte tutulur, asla kaydedilmez ve kapatıldığında unutulur.";
        if let Some(v) = super::settings::toggle_row(ui, t, "İstek Günlüğü", desc, ex.request_log) {
            self.prefs.experiments.request_log = v;
            self.request_log.open = v;
            changed = true;
        }
        if self.prefs.experiments.request_log {
            let label = if self.request_log.open { "İstek Günlüğünü Kapat" } else { "İstek Günlüğünü Aç" };
            if super::settings::secondary_button(ui, t, label).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                self.request_log.open = !self.request_log.open;
            }
        }
        ui.add_space(12.0);
        ui.label(RichText::new("Ctrl + Shift + K: açık olan web sayfasının (giriş, captcha veya oynatıcı) geliştirici araçlarını (DevTools) açar. Web sayfası yokken RustCord'un kendi günlük penceresini açar.").size(13.0).color(t.text_muted));
        let label = if self.console.open { "RustCord Günlüğünü Kapat" } else { "RustCord Günlüğünü Aç" };
        if super::settings::secondary_button(ui, t, label).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.console.open = !self.console.open;
        }
        if changed {
            self.save_prefs();
        }
    }
}
