; Tablo Birleştirici kurulum programı: ISCC /DKaynak=<release klasörü> kurulum.iss
#define Ad "Tablo Birleştirici"
#define Kimlik "E208DD93-4CB6-591A-967A-809D34D2E1D8"
#define Exe "TabloBirlestirici.exe"
#ifndef Kaynak
  #define Kaynak SourcePath + "..\target\release"
#endif
#define Surum GetStringFileInfo(Kaynak + "\" + Exe, "ProductVersion")
#define Site "https://github.com/mstfb1459-bit/tablo-birlestirici"
#ifndef Cikti
  #define Cikti SourcePath + "..\indir"
#endif
#define CiktiAdi "TabloBirlestirici-Setup"
#define Simge SourcePath + "logo.ico"
#define Resim SourcePath + "logo.png"
#define YanResim SourcePath + "yan.png"
#define Kilit "Local\Corseus.TabloBirlestirici"
#define Veri "{localappdata}\Corseus\TabloBirlestirici"

#include "sablon.iss"

[Files]
Source: "{#Kaynak}\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
