# VELA Tarayıcı v2.0

**Hızlı. Reklamsız. Gizlilik Odaklı. Saf Rust.**

VELA, **Rust** (`tao` + `wry` + **WebView2 / Chromium**) ile geliştirilmiş, **%100 Türkçe**, kurulum gerektirmeyen, **GitHub Actions** üzerinde derlenen ve **otomatik güncelleme** destekli masaüstü web tarayıcısıdır.

## v2.0 Özellikleri

- **Sekme Yönetimi:** Çoklu sekme, **Sekme Sabitleme (Pin)**, **Sekme Sesi Susturma (Mute)**, **Kapatılan Sekmeyi Geri Açma (`Ctrl+Shift+T`)** ve **Oturum Geri Yükleme**.
- **Gizli Sekme (`Ctrl+Shift+N`):** İzole WebView2 oturumu; geçmişe ve şifre kasasına hiçbir şey kaydedilmez.
- **Dahili Reklam & Gizlilik Kalkanı:**
  - **YouTube, Twitch, Kick** reklamlarını otomatik engeller ve canlı sayaç gösterir.
  - **Çerez Bildirimlerini Otomatik Gizle** ve **Do Not Track / GPC** koruması.
  - **Site Bazlı İstisna (Allowlist):** İstediğiniz sitede kalkanı tek tıkla kapatıp açabilirsiniz.
- **Otomatik Şifre Kasası & Şifre Üretici:** HTTPS sitelerde şifreleri yerel olarak (`%APPDATA%\VELA\vault.json`) kaydeder, otomatik doldurur, arama yapar ve tek tıkla güçlü rastgele şifre üretir.
- **İndirmeler Yöneticisi (`Ctrl+J`):** İndirilen dosyaları listeler ve tek tıkla klasörü açar.
- **Sayfada Bul (`Ctrl+F`) & Resim İçinde Resim (PiP):** Hızlı metin arama ve YouTube/Twitch/Kick videolarını yüzen pencereye alma.
- **4 Canlı Tema:** Aurora, Gece (Obsidian), Kızıl (Crimson) ve Zümrüt (Emerald).
- **Yer İmleri Çubuğu (`Ctrl+Shift+B`) & Komut Paleti (`Ctrl+K`):** Tüm işlemlere anında klavyeden erişim.
- **Yakınlaştırma (`Ctrl++` / `Ctrl+-` / `Ctrl+0`) & Yazdırma (`Ctrl+P`).**
- **Otomatik Güncelleme (GitHub Releases):** Yeni sürümde tek tıkla indirip günceller.

## Klavye Kısayolları

| Kısayol | İşlev |
|---|---|
| `Ctrl + T` | Yeni sekme |
| `Ctrl + Shift + N` | Gizli sekme |
| `Ctrl + W` | Sekmeyi kapat |
| `Ctrl + Shift + T` | Kapatılan son sekmeyi geri aç |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Sonraki / önceki sekme |
| `Ctrl + 1..9` | Belirli sekmeye geç |
| `Ctrl + L` | Adres çubuğuna odaklan |
| `Ctrl + K` | Hızlı komut paleti |
| `Ctrl + F` | Sayfada bul |
| `Ctrl + R` / `F5` | Sayfayı yenile |
| `Ctrl + +` / `Ctrl + -` / `Ctrl + 0` | Yakınlaştır / Uzaklaştır / %100 |
| `Ctrl + D` | Yer imi ekle / kaldır |
| `Ctrl + Shift + B` | Yer imleri çubuğunu aç / kapat |
| `Ctrl + H` | Geçmiş |
| `Ctrl + J` | İndirmeler |
| `Ctrl + P` | Yazdır |
| `F11` | Tam ekran |
| `F12` | Geliştirici Araçları (DevTools) |

## GitHub'da Derleme ve Otomatik Güncelleme

```powershell
git add .
git commit -m "feat: VELA v2.0 full pro suite"
git push
git tag v2.0.0
git push origin v2.0.0
```
