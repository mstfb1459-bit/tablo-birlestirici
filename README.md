# Tablo Birleştirici / Table Merger

[English below](#english)

**Program:** `indir\TabloBirlestirici-Setup.exe` (kurulum / installer) · `indir\TabloBirlestirici.exe` (kurmadan çalışır / no install needed) · Windows 10/11

![Tablo Birleştirici](resimler/ana.png)

Dosyaları pencereye bırak. Aynı adlı sütunlar, yerleri farklı olsa bile alt alta gelir. Hangi satırın hangi dosyadan geldiğini renginden görürsün; tek tıkla yeni bir Excel dosyası olarak kaydedersin. Ücretsiz ve açık kaynaktır, Rust ile yazıldı, MIT lisanslıdır. Türkçe ve İngilizce kullanılır.

Yapan: Claude Opus 5.6 (programı tasarlayıp yazdı, gerçek ekranda denedi).

- Sütunları adından eşleştirir, sıraları farklı olabilir
- Adı farklı ama anlamı aynı sütunları sen birleştirirsin (Alıcı ve Müşteri gibi)
- Dosyaların altındaki toplam satırlarını istersen almaz
- Aynı satır iki kez geçiyorsa birini alır
- Her satırın yanına geldiği dosyanın adını yazabilir
- Ay adlı dosyaları takvim sırasına koyar, sürükleyerek değiştirirsin
- Dosyayı Excel'de değiştirip dönersen tablo kendini yeniler
- Excel ya da CSV olarak kaydeder
- Renkleri sen seçersin: hazır paletler, istediğin ana renk ve zemin

| Alıcı sütununu Müşteri ile birleştirme | Her satırın yanında geldiği dosya |
|---|---|
| ![Alıcı sütununu Müşteri ile birleştirme](resimler/menu.png) | ![Her satırın yanında geldiği dosya](resimler/tek.png) |

## Bilmen iyi olur

- Senin dosyalarına dokunmaz, sonucu hep yeni bir dosyaya yazar.
- Yalnız hücrelerdeki değerleri alır; renkler, formüller ve grafikler yeni dosyaya geçmez.
- Şifreli Excel dosyalarını açamaz.
- Program imzalı değildir. Windows ilk açılışta "bilinmeyen yayıncı" uyarısı gösterebilir.

## Derleme

1. [Rust](https://rustup.rs) kur, `x86_64-pc-windows-gnu` araç takımını seç.
2. mingw-w64 kur ve `bin` klasörünü PATH'e ekle (`gcc` ve `windres` gerekir).
3. Bu klasörde `cargo build --release` çalıştır. Program `target\release\TabloBirlestirici.exe` olarak çıkar.

Klasör yolunda Türkçe harf varsa derlemeden önce `CARGO_TARGET_DIR` ile sade bir yol ver, örneğin `C:\derleme`.

---

<a id="english"></a>

# Table Merger

Drop your files on the window. Columns with the same name line up, even when their order differs. Colors show which file each row came from, and one click saves it all as a new Excel file. Free and open source, written in Rust, MIT licensed. Works in English and Turkish.

Made by Claude Opus 5.6 (designed, wrote and tested it on a real screen).

- Matches columns by name, whatever their order
- Lets you join columns that mean the same thing, such as Buyer and Customer
- Can skip the total rows at the bottom of each file
- Can keep only one copy of duplicate rows
- Can write the source file name next to every row
- Puts files named after months in calendar order; drag to change it
- Refreshes when you edit a file in Excel and come back
- Saves as Excel or CSV
- Pick your own colors: ready palettes, or any main and background color

| Joining the Buyer column with Customer | The source file next to every row |
|---|---|
| ![Joining the Buyer column with Customer](resimler/menu.png) | ![The source file next to every row](resimler/tek.png) |

## Good to know

- It never changes your files; the result always goes into a new one.
- It takes cell values only. Colors, formulas and charts are not carried over.
- It can't open password-protected Excel files.
- The program is not signed. Windows may show an "unknown publisher" warning on first run.

## Build

1. Install [Rust](https://rustup.rs) with the `x86_64-pc-windows-gnu` toolchain.
2. Install mingw-w64 and add its `bin` folder to PATH (`gcc` and `windres` are needed).
3. Run `cargo build --release` here. The program appears at `target\release\TabloBirlestirici.exe`.

## Kullanılan parçalar / Built with

- [egui / eframe](https://github.com/emilk/egui) (MIT / Apache-2.0)

