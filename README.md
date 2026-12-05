# RustCord

**Yapımcı:** Pasha Bey (Pasha Bey Grupu PeX)

Ekran Paylaşımı Özelliği Şuanda Çalışmamakta. En Kısa Sürede Düzeltilecek

RustCord, Rust ve `egui` kullanılarak geliştirilmiş, Electron veya web tarayıcı motoru içermeyen, ultra hızlı ve yerel (native) bir Discord masaüstü istemcisidir.

---

## Öne Çıkan Özellikler

- **Yüksek Performans ve Düşük Bellek Kullanımı:** Tamamen Rust ile yazılmıştır; saniyeler içinde değil milisaniyeler içinde açılır.
- **Discord Masaüstü Tasarımı:** Sunucu çubuğu, kanal listesi, sohbet alanı, üye listesi, üst başlık ve alt kullanıcı paneliyle klasik Discord yerleşimi.
- **Tam Nitro Tema Desteği:** Nitro gradient temaları, koyu/açık temalar ve tüm arayüz bileşenlerinde tutarlı tema uyumu.
- **Gelişmiş Tipografi ve Unicode Desteği:** `gg sans` / `rrsans` yazı tipleri, GPOS kerning, sağdan sola (RTL) Arapça/İbranice şekillendirme ve Matematiksel Alfanümerik semboller (`𝐀𝐚`, `𝒜𝒶`, `𝔸𝕒` vb.) dahil kapsamlı sistem fontu fallback desteği.
- **Yerleşik Rencord Mod Sistemi (Vencord / BetterDiscord Esintili):**
  - `DisableCallIdle`: 3 dakika seste tek başına kalınca aramadan atılmayı engeller.
  - `MessageLogger`: Silinen ve düzenlenen mesajları yerel olarak saklar ve gösterir.
  - `ClearURLs`: Gönderilen bağlantılardaki izleme parametrelerini temizler.
  - `MessageSelect`: Mesaj seçme ve kopyalama kolaylığı sağlar.
  - `SilentTyping`: Yazıyor göstergesini gizler.
  - `ShowHiddenChannels`: Gizli kanalları kilitli olarak gösterir.
  - `AlwaysAnimate`: Avatar, emoji ve sunucu ikonlarını sürekli oynatır.
  - `BetterFolders`: Sunucu klasörlerini otomatik yönetir.
  - `MentionAvatars`, `NoBlockedMessages`, `CopyUserURLs`, `ShikiCodeblocks`, `AnonymiseFileNames`, `FixSpotifyEmbeds`.
- **Özel CSS (QuickCSS) ve Tema Desteği:** `Ayarlar → Temalar` altından Vencord tarzı QuickCSS ile anlık arayüz özelleştirme.

---

## Derleme ve Çalıştırma

```bash
# Geliştirme derlemesi
cargo run -p rustcord

# Release (yüksek performans) derlemesi
cargo build --release -p rustcord
```

## Testler

```bash
cargo test -p rustcord --bin rustcord
```

---

> **Uyarı:** RustCord resmî bir Discord istemcisi değildir ve Discord Inc. tarafından onaylanmamıştır. Üçüncü taraf istemci kullanımı Discord Hizmet Şartları'na aykırı olabilir; sorumluluk kullanıcıya aittir.
Project Phoenix Projesi ile Bağlantılı Değildir 

### (c) Pasha Network LLC. 2025-2026, All Rights Reserved.
