//! Dosyaları tek tabloda toplar. Hücreler kopyalanmaz; satırın hangi dosyada olduğu tutulur.

use corseus_ortak::tablo::{ay_mi, sade, tarih_mi, Huc, Sayfa};
use std::{
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
    path::PathBuf,
    sync::Arc,
    time::SystemTime,
};

#[derive(Clone)]
pub struct Kaynak {
    /// Rengin sırası; dosya taşınsa da rengi değişmez.
    pub renk: usize,
    pub yol: PathBuf,
    /// Dosyada birden çok dolu sayfa varsa sayfa adı.
    pub sayfa: String,
    pub ad: String,
    pub basliklar: Vec<String>,
    /// Sütun anahtarları: aynı adlı sütunlar eşleşsin diye sadeleşmiş ad.
    pub anahtar: Vec<String>,
    pub satirlar: Vec<Vec<Huc>>,
    pub zaman: Option<SystemTime>,
}

/// Başlık satırı: ilk satırlar içinde, tablonun enini dolduran ilk yazı satırı.
fn baslik_bul(s: &[Vec<Huc>]) -> Option<usize> {
    let dolu = |r: &Vec<Huc>| r.iter().filter(|h| !h.bos()).count();
    let en = s.iter().take(60).map(dolu).max().unwrap_or(0);
    let i = s.iter().take(25).position(|r| dolu(r) * 10 >= en * 6 && dolu(r) > 0)?;
    let r = &s[i];
    let yazi = r.iter().filter(|h| !h.bos()).all(|h| matches!(h, Huc::Yazi(m) if tarih_mi(m, false).is_none()));
    if !yazi {
        // 2024, 2025 gibi yıl başlıkları da başlıktır; ilk hücresi yazı olmalı.
        let yil = r.iter().filter(|h| !h.bos()).all(|h| matches!(h, Huc::Yazi(_)) || matches!(h, Huc::Sayi(n) if (1990.0..2100.0).contains(n) && n.fract() == 0.0));
        return (yil && matches!(r.iter().find(|h| !h.bos()), Some(Huc::Yazi(_)))).then_some(i);
    }
    // Baştan sona yazı olan tablo: başlık, altındaki satırlarda yinelenmez.
    let alt = s.get(i + 1)?;
    let farkli = alt.iter().zip(r).any(|(a, b)| !a.bos() && a != b);
    farkli.then_some(i)
}

pub fn kaynaklar(yol: PathBuf, ad: &str, l: Vec<Sayfa>, zaman: Option<SystemTime>) -> Vec<Kaynak> {
    let mut l: Vec<Sayfa> = l.into_iter().filter(|s| s.satirlar.iter().any(|r| r.iter().any(|h| !h.bos()))).collect();
    let cok = l.len() > 1;
    l.drain(..)
        .filter_map(|mut s| {
            let b = baslik_bul(&s.satirlar);
            let en = s.satirlar.iter().map(Vec::len).max().unwrap_or(0);
            let mut sutun: Vec<String> = (0..en).map(|j| b.and_then(|b| s.satirlar[b].get(j)).map(|h| h.metin().split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default()).collect();
            if let Some(b) = b {
                s.satirlar.drain(..=b);
            }
            s.satirlar.retain(|r| r.iter().any(|h| !h.bos()));
            // Ne adı ne de içeriği olan sütun atılır.
            let kalan: Vec<usize> = (0..en).filter(|j| !sutun[*j].is_empty() || s.satirlar.iter().any(|r| r.get(*j).is_some_and(|h| !h.bos()))).collect();
            if kalan.len() < en {
                for r in &mut s.satirlar {
                    *r = kalan.iter().map(|j| r.get_mut(*j).map(std::mem::take).unwrap_or_default()).collect();
                }
                sutun = kalan.iter().map(|j| std::mem::take(&mut sutun[*j])).collect();
            }
            let anahtar = anahtarlar(&sutun);
            (!s.satirlar.is_empty()).then(|| Kaynak { renk: 0, yol: yol.clone(), ad: if cok { format!("{ad} · {}", s.ad) } else { ad.into() }, sayfa: if cok { s.ad } else { String::new() }, basliklar: sutun, anahtar, satirlar: s.satirlar, zaman })
        })
        .collect()
}

impl Kaynak {
    pub fn baslikli(&self) -> bool {
        self.basliklar.iter().any(|b| !b.is_empty())
    }
    /// Başlık sanılan satır aslında veriyse geri konur; değilse ilk satır başlık olur.
    pub fn baslik_cevir(&self) -> Kaynak {
        let mut k = self.clone();
        let en = k.basliklar.len();
        if self.baslikli() {
            k.satirlar.insert(0, k.basliklar.drain(..).map(|m| if m.is_empty() { Huc::Bos } else { Huc::Yazi(m) }).collect());
            k.basliklar = vec![String::new(); en];
        } else if k.satirlar.len() > 1 {
            let r = k.satirlar.remove(0);
            k.basliklar = (0..en).map(|j| r.get(j).map(|h| h.metin().trim().to_string()).unwrap_or_default()).collect();
        }
        k.anahtar = anahtarlar(&k.basliklar);
        k
    }
}
fn anahtarlar(l: &[String]) -> Vec<String> {
    let mut say: HashMap<String, usize> = HashMap::new();
    l.iter()
        .enumerate()
        .map(|(j, m)| {
            let a: String = sade(m).chars().filter(|c| c.is_alphanumeric()).collect();
            let a = if a.is_empty() { format!("#{}", j + 1) } else { a };
            let n = say.entry(a.clone()).or_default();
            *n += 1;
            if *n > 1 { format!("{a}#{n}") } else { a }
        })
        .collect()
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Par {
    Sayi(u64),
    Yazi(String),
}
/// Ocak, Şubat, Mart… ve 2, 10 insan gibi sıralanır; yıl öne geçer.
fn sira(ad: &str) -> Vec<Par> {
    let m = sade(ad);
    let (mut l, mut yil) = (vec![], vec![]);
    let mut c = m.chars().peekable();
    while let Some(k) = c.peek().copied() {
        let mut p = String::new();
        if k.is_ascii_digit() {
            while let Some(k) = c.next_if(char::is_ascii_digit) {
                p.push(k);
            }
            let n = p.parse().unwrap_or(u64::MAX);
            if (1990..2100).contains(&n) { yil.push(Par::Sayi(n)) } else { l.push(Par::Sayi(n)) }
        } else if k.is_alphabetic() {
            while let Some(k) = c.next_if(|k| k.is_alphabetic()) {
                p.push(k);
            }
            l.push(ay_mi(&p).map_or(Par::Yazi(p), |a| Par::Sayi(a as u64)));
        } else {
            c.next();
        }
    }
    yil.extend(l);
    yil
}
pub fn sirala(l: &mut [Arc<Kaynak>]) {
    l.sort_by_cached_key(|k| sira(&k.ad));
}

#[derive(Clone, Default)]
pub struct Kural {
    /// Elle eşlenen sütun: anahtar -> asıl anahtar.
    pub es: HashMap<String, String>,
    pub gizli: HashSet<String>,
    pub tek: bool,
    pub toplamsiz: bool,
}
pub struct Sutun {
    pub anahtar: String,
    pub ad: String,
    /// Her kaynakta kaçıncı sütun.
    pub yer: Vec<Option<u32>>,
    pub tarih: bool,
}
#[derive(Default)]
pub struct Sonuc {
    pub sutun: Vec<Sutun>,
    /// (kaynak, satır)
    pub satir: Vec<(u32, u32)>,
    /// Her kaynağın sonuçtaki ilk satırı ve satır sayısı.
    pub aralik: Vec<(usize, usize)>,
    pub cift: usize,
    pub toplam: usize,
}

fn toplam_mi(r: &[Huc]) -> bool {
    let Some(Huc::Yazi(m)) = r.iter().find(|h| !h.bos()) else { return false };
    let m = sade(m);
    let m = m.trim_end_matches([':', '=', ' ']);
    matches!(m, "toplam" | "genel toplam" | "ara toplam" | "yekun" | "total" | "grand total" | "subtotal" | "sum")
}

impl Sonuc {
    pub fn kur(l: &[Arc<Kaynak>], k: &Kural, dur: &dyn Fn() -> bool) -> Sonuc {
        let mut s = Sonuc::default();
        let mut yer: HashMap<&str, usize> = HashMap::new();
        for (i, ky) in l.iter().enumerate() {
            for (j, a) in ky.anahtar.iter().enumerate() {
                let asil = k.es.get(a).unwrap_or(a);
                if k.gizli.contains(asil) {
                    continue;
                }
                let n = *yer.entry(asil).or_insert_with(|| {
                    s.sutun.push(Sutun { anahtar: asil.clone(), ad: String::new(), yer: vec![None; l.len()], tarih: false });
                    s.sutun.len() - 1
                });
                let su = &mut s.sutun[n];
                if su.ad.is_empty() && a == asil {
                    su.ad = ky.basliklar[j].clone();
                }
                // Aynı dosyada iki sütun birleşirse ilki kalır, boşsa öteki okunur.
                if su.yer[i].is_none() {
                    su.yer[i] = Some(j as u32);
                }
            }
        }
        for (n, su) in s.sutun.iter_mut().enumerate() {
            if su.ad.is_empty() {
                su.ad = corseus_ortak::ikif!("Sütun {}", "Column {}", n + 1);
            }
            su.tarih = l.iter().zip(&su.yer).any(|(k, y)| y.is_some_and(|y| k.satirlar.iter().take(200).any(|r| matches!(r.get(y as usize), Some(Huc::Tarih(_))))));
        }
        let mut gorulen: HashSet<u128> = HashSet::new();
        for (i, ky) in l.iter().enumerate() {
            let ilk = s.satir.len();
            for (n, r) in ky.satirlar.iter().enumerate() {
                if n % 4096 == 0 && dur() {
                    return s;
                }
                if k.toplamsiz && toplam_mi(r) {
                    s.toplam += 1;
                    continue;
                }
                if k.tek && !gorulen.insert(parmak(&s.sutun, i, r)) {
                    s.cift += 1;
                    continue;
                }
                s.satir.push((i as u32, n as u32));
            }
            s.aralik.push((ilk, s.satir.len() - ilk));
        }
        s
    }
    /// Sonuçtaki hücre; yazıyla duran tarih, tarih sütununda tarihe döner.
    pub fn huc(&self, l: &[Arc<Kaynak>], satir: usize, sutun: usize) -> Huc {
        let (k, r) = self.satir[satir];
        let su = &self.sutun[sutun];
        let h = su.yer[k as usize].and_then(|y| l[k as usize].satirlar[r as usize].get(y as usize)).cloned().unwrap_or_default();
        match h {
            Huc::Yazi(m) if su.tarih => tarih_mi(&m, false).map_or(Huc::Yazi(m), Huc::Tarih),
            h => h,
        }
    }
    /// Kaydedilecek tablo; `kaynak` doluysa sona dosya adı sütunu eklenir.
    pub fn tablo(&self, l: &[Arc<Kaynak>], kaynak: Option<&str>, dur: &dyn Fn() -> bool) -> Vec<Vec<Huc>> {
        let mut t = Vec::with_capacity(self.satir.len() + 1);
        t.push(self.sutun.iter().map(|s| Huc::Yazi(s.ad.clone())).chain(kaynak.map(|k| Huc::Yazi(k.into()))).collect());
        for i in 0..self.satir.len() {
            if i % 4096 == 0 && dur() {
                break;
            }
            t.push((0..self.sutun.len()).map(|j| self.huc(l, i, j)).chain(kaynak.map(|_| Huc::Yazi(l[self.satir[i].0 as usize].ad.clone()))).collect());
        }
        t
    }
}
fn parmak(s: &[Sutun], i: usize, r: &[Huc]) -> u128 {
    let mut h = [std::collections::hash_map::DefaultHasher::new(), std::collections::hash_map::DefaultHasher::new()];
    1u8.hash(&mut h[1]);
    for su in s {
        let m = su.yer[i].and_then(|y| r.get(y as usize));
        let m: std::borrow::Cow<str> = match m {
            Some(Huc::Yazi(m)) => match su.tarih.then(|| tarih_mi(m, false)).flatten() {
                Some(t) => Huc::Tarih(t).metin().into_owned().into(),
                None => m.trim().into(),
            },
            Some(h) => h.metin(),
            None => "".into(),
        };
        for h in &mut h {
            m.hash(h);
        }
    }
    (h[0].finish() as u128) << 64 | h[1].finish() as u128
}

#[cfg(test)]
mod test {
    use super::*;
    use corseus_ortak::tablo::csv_coz;
    fn k(ad: &str, m: &str) -> Vec<Arc<Kaynak>> {
        let s = csv_coz(m, ';', 1000).into_iter().map(|r| r.into_iter().map(|m| if m.is_empty() { Huc::Bos } else { m.parse().map(Huc::Sayi).unwrap_or(Huc::Yazi(m)) }).collect()).collect();
        kaynaklar(ad.into(), ad, vec![Sayfa { ad: "S".into(), satirlar: s }], None).into_iter().map(Arc::new).collect()
    }
    #[test]
    fn birlesir() {
        let mut l = k("Şubat.xlsx", "Ürün;TARİH;Tutar;Not\nKalem;02.02.2026;5;a\nToplam;;5;\n");
        l.extend(k("Ocak.xlsx", "Satış raporu;;\n;;\nTarih;Ürün;Tutar (TL)\n03.01.2026;Kalem;12\n04.01.2026;Silgi;3\n04.01.2026;Silgi;3\n"));
        sirala(&mut l);
        assert_eq!(l[0].ad, "Ocak.xlsx");
        assert_eq!(l[0].basliklar, ["Tarih", "Ürün", "Tutar (TL)"]);
        let mut r = Kural { tek: true, toplamsiz: true, ..Default::default() };
        let s = Sonuc::kur(&l, &r, &|| false);
        assert_eq!(s.sutun.iter().map(|s| s.ad.as_str()).collect::<Vec<_>>(), ["Tarih", "Ürün", "Tutar (TL)", "Tutar", "Not"]);
        assert_eq!((s.satir.len(), s.cift, s.toplam), (3, 1, 1));
        assert_eq!(s.huc(&l, 2, 1), Huc::Yazi("Kalem".into()));
        r.es.insert("tutar".into(), "tutartl".into());
        r.gizli.insert("not".into());
        let s = Sonuc::kur(&l, &r, &|| false);
        assert_eq!(s.sutun.len(), 3);
        assert_eq!(s.huc(&l, 2, 2), Huc::Sayi(5.0));
        assert_eq!(s.tablo(&l, Some("Dosya"), &|| false)[3][3], Huc::Yazi("Şubat.xlsx".into()));
    }
    #[test]
    fn sirali() {
        let mut a: Vec<&str> = vec!["Satış 10", "Satış 2", "Aralık 2025", "Mart 2026", "Ocak 2026", "Kasım 2025"];
        a.sort_by_key(|a| sira(a));
        assert_eq!(a, ["Kasım 2025", "Aralık 2025", "Ocak 2026", "Mart 2026", "Satış 2", "Satış 10"]);
    }
    #[test]
    fn basliksiz() {
        let l = k("a", "Kalem;5\nSilgi;3\n");
        assert_eq!((l[0].satirlar.len(), l[0].anahtar[0].as_str()), (2, "#1"));
    }
}