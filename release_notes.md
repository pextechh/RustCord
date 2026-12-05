# RustCord v0.4.39 — Sürüm Notları

**Yapımcı:** Pasha Bey (`pextechh`)

## Öne Çıkan Yenilikler
- **Gelişmiş Tipografi ve Unicode Desteği:**
  - Linux (`NotoSansMath`, `DejaVuMathTeXGyre`, `NotoSansSymbols`, `NotoSansSymbols2`, `NotoSansArabic`, `NotoSansHebrew`, `NotoSans`) ve Windows (`cambria.ttc`) için kapsamlı sistem fontu fallback desteği eklendi; stilize Unicode ve Matematiksel Alfanümerik karakterlerdeki kare (`□`) görünümü giderildi.
  - Arayüz etiketlerinde `gg sans` / `rrsans` Medium (500) ağırlığı kullanılarak aşırı kalın font görünümü düzeltildi.
- **Discord Masaüstü Deneyimi:**
  - Grup DM'lerde özel ikon olmadığında tek harf yerine orijinal Discord'daki gibi üst üste binen 2 üye avatarı veya grup ikonu gösterimi eklendi.
  - İlk açılışta otomatik olarak ilk sunucuya atlama sorunu giderildi; istemci artık doğrudan **Ana Sayfa / Arkadaşlar** ekranında açılıyor.
  - Nitro tema ve gradient desteği tüm arayüz bileşenlerinde tutarlı şekilde korundu.
- **Rencord Eklentileri (14 Yerleşik Eklenti):**
  - Yeni eklenenler: `DisableCallIdle` (3 dakika sesli arama boşta kalma atmasını engeller), `ReadAllNotifications`, `SilentTyping`, `ShowHiddenChannels`, `AlwaysAnimate`, `BetterFolders`, `MentionAvatars`, `NoBlockedMessages`, `CopyUserURLs`, `ShikiCodeblocks`, `AnonymiseFileNames`, `FixSpotifyEmbeds`.
  - Mevcut eklentiler: `MessageLogger`, `ClearURLs`, `MessageSelect`.
  - `Ayarlar → Temalar → QuickCSS` üzerinden anlık özel CSS desteği.
- **Tek Tıkla Kurulum:**
  - Derleme veya Rust gerektirmeyen, doğrudan hazır ikiliyi kuran ve masaüstü kısayolu oluşturan `rustcord-setup.sh` kurulum paketi.

## Kurulum (Linux — Tek Komutla)
```bash
git clone https://github.com/pextechh/RustCord.git && cd RustCord && chmod +x install.sh && ./install.sh
```

*(Veya Release sayfasından `rustcord-setup.sh` dosyasını indirip doğrudan çalıştırabilirsin:)*
```bash
chmod +x rustcord-setup.sh && ./rustcord-setup.sh
```
