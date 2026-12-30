#![windows_subsystem = "windows"]
//! Tablo Birleştirici: Excel ve CSV dosyalarını aynı adlı sütunlarından tek tabloda toplar.

mod kat;

use corseus_ortak::{
    depo::{bitti, guvenli_yaz, Depo, Is},
    dil::iki,
    dosya::{self, Neyi},
    egui::{self, pos2, vec2, Align, Align2, Color32, Id, Layout, Mesh, Rect, Rounding, ScrollArea, Sense, Shape, Stroke, Ui, UiBuilder, WidgetInfo, WidgetType},
    ikif,
    kabuk::{self, sayi, Bilgi, Kabuk, Uygulama},
    tablo::{self, Csv, Huc},
    tema::{self, ikon, ince, kalin, yazi, Tur},
    ton,
};
use kat::{Kaynak, Kural, Sonuc};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};

static BILGI: Bilgi = Bilgi {
    kimlik: "TabloBirlestirici",
    ad: ("Tablo Birleştirici", "Table Merger"),
    surum: env!("CARGO_PKG_VERSION"),
    simge: include_bytes!(concat!(env!("OUT_DIR"), "/simge64.rgba")),
    takim: [0xF3F1FA, 0xE6E2F4, 0xFFFFFF, 0xF6F4FC, 0xD5CFEA, 0x2B2546, 0x655E82, 0x5B48B8, 0x4A399C, 0x8F7EE0, 0x2B2546],
    boy: [1060.0, 680.0],
    en_az: [820.0, 520.0],
    tepsili: false,
    yazilar: &[],
};
const RENK: [u32; 8] = [0xE2725B, 0x4F9FCF, 0xDFA83C, 0x6FB37A, 0x9B7FD1, 0xD9739F, 0x4DB3A8, 0xA68A64];
const SATIR: f32 = 27.0;
const BASLIK: f32 = 44.0;
const SOL: f32 = 214.0;
const SERIT: f32 = 74.0;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Veri {
    tek: bool,
    toplamsiz: bool,
    kaynak: bool,
}
impl Default for Veri {
    fn default() -> Self {
        Veri { tek: false, toplamsiz: true, kaynak: false }
    }
}
type Okunan = (Vec<Kaynak>, Vec<String>, bool);

struct Program {
    d: Depo<Veri>,
    l: Vec<Arc<Kaynak>>,
    kural: Kural,
    s: Arc<Sonuc>,
    /// Sonuç yeniden kurulmalı.
    kirli: bool,
    kur: Option<Is<(Sonuc, Vec<Arc<Kaynak>>)>>,
    oku: Option<Is<Okunan>>,
    sec: Option<Is<Vec<PathBuf>>>,
    yer: Option<Is<Option<PathBuf>>>,
    yaz: Option<Is<Result<PathBuf, String>>>,
    cikti: Option<PathBuf>,
    /// Kaydırma isteği: sonucun satırı.
    git: Option<usize>,
    tut: Option<(usize, f32)>,
    silinen: Option<(Vec<Arc<Kaynak>>, Kural)>,
    onde: bool,
}

fn main() {
    kabuk::calistir(&BILGI, |k| Program {
        d: Depo::ac(k.veri.join("secim.json")),
        l: vec![],
        kural: Kural::default(),
        s: Arc::default(),
        kirli: false,
        kur: None,
        oku: None,
        sec: None,
        yer: None,
        yaz: None,
        cikti: None,
        git: None,
        tut: None,
        silinen: None,
        onde: true,
    });
}
fn renk(i: usize) -> Color32 {
    ton::renk(RENK[i % RENK.len()])
}
fn zaman(y: &std::path::Path) -> Option<std::time::SystemTime> {
    y.metadata().ok()?.modified().ok()
}
/// Sığmayan yazının sonu "…" olur.
fn kisalt(p: &egui::Painter, m: &str, f: egui::FontId, c: Color32, en: f32) -> Arc<egui::Galley> {
    let mut j = egui::text::LayoutJob::simple_singleline(m.into(), f, c);
    j.wrap = egui::text::TextWrapping::truncate_at_width(en);
    p.layout_job(j)
}

impl Program {
    fn dosyalar(&mut self, k: &mut Kabuk, y: Vec<PathBuf>, yenile: bool) {
        let mut y = if yenile { y } else { dosya::topla(&y, &tablo::UZANTILAR) };
        // Excel'in açık dosya için bıraktığı gizli kopya
        y.retain(|y| !dosya::ad(y).starts_with("~$") && (yenile || !self.l.iter().any(|k| k.yol == *y)));
        if y.is_empty() {
            if !yenile {
                k.soyle(iki("Eklenecek yeni tablo yok.", "No new tables to add."));
            }
            return;
        }
        if self.oku.is_some() {
            return k.soyle(iki("Önceki dosyalar okunuyor, az bekle.", "Still reading the previous files."));
        }
        self.oku = Some(Is::basla(&k.ctx, move |p| {
            p.toplam(y.len() as u64);
            let (mut l, mut h) = (vec![], vec![]);
            for y in y {
                if p.durdu() {
                    break;
                }
                let ad = dosya::ad(&y);
                p.de(&ad);
                let z = zaman(&y);
                match tablo::oku(&y, true) {
                    Ok((s, _)) => {
                        let k = kat::kaynaklar(y, &ad, s, z);
                        if k.is_empty() {
                            h.push(ikif!("{ad} boş.", "{ad} is empty."));
                        }
                        l.extend(k);
                    }
                    Err(e) => h.push(format!("{ad} {e}.")),
                }
                p.ekle(1);
            }
            (l, h, yenile)
        }));
    }
    fn kaydet(&mut self, k: &Kabuk, y: PathBuf) {
        let (s, l, kay) = (self.s.clone(), self.l.clone(), self.d.kaynak);
        self.yaz = Some(Is::basla(&k.ctx, move |p| {
            let dur = || p.durdu();
            let t = s.tablo(&l, kay.then(|| iki("Dosya", "File")), &dur);
            let b = if dosya::uzanti(&y) == "csv" { tablo::csv(&t, Csv { ayrac: if corseus_ortak::dil::ingilizce() { ',' } else { ';' } }).into_bytes() } else { tablo::xlsx(iki("Birleşik", "Merged"), &t, true, &dur)? };
            guvenli_yaz(&y, &b).map_err(|_| ikif!("{} yazılamadı. Excel'de açıksa kapatıp yeniden dene.", "Couldn't write {}. If it is open in Excel, close it and try again.", dosya::ad(&y)))?;
            Ok(y)
        }));
    }
    fn cikar(&mut self, k: &mut Kabuk, i: Option<usize>) {
        self.silinen = Some((self.l.clone(), self.kural.clone()));
        match i {
            Some(i) => {
                let ad = self.l.remove(i).ad.clone();
                k.soyle_dugme(ikif!("{ad} çıkarıldı.", "{ad} removed."), iki("Geri al", "Undo"), 1);
            }
            None => {
                self.l.clear();
                self.kural = Kural::default();
                k.soyle_dugme(iki("Liste boşaltıldı, dosyaların yerinde duruyor.", "List cleared. Your files are untouched."), iki("Geri al", "Undo"), 1);
            }
        }
        self.kirli = true;
    }

    fn kartlar(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) -> Vec<Rect> {
        let n = self.l.len();
        let mut yerler = vec![Rect::NOTHING; n];
        let boy = 46.0;
        let ara = 9.0;
        let mut is = None;
        ui.allocate_new_ui(UiBuilder::new().max_rect(r), |ui| {
            ScrollArea::vertical().id_salt("kartlar").auto_shrink(false).show(ui, |ui| {
                let (a, _) = ui.allocate_exact_size(vec2(SOL, n as f32 * (boy + ara)), Sense::hover());
                for i in 0..n {
                    let mut q = Rect::from_min_size(a.min + vec2(0.0, i as f32 * (boy + ara)), vec2(SOL, boy));
                    let c = ui.interact(q, Id::new(("kart", &self.l[i].yol, &self.l[i].sayfa)), Sense::click_and_drag());
                    if c.drag_started() {
                        self.tut = Some((i, 0.0));
                    }
                    if let Some((t, d)) = &mut self.tut {
                        if *t == i {
                            *d += c.drag_delta().y;
                            q = q.translate(vec2(0.0, *d));
                            let hedef = ((q.center().y - a.top()) / (boy + ara)).floor().clamp(0.0, n as f32 - 1.0) as usize;
                            if c.drag_stopped() {
                                is = Some((hedef, i));
                            }
                        }
                    }
                    yerler[i] = q;
                    let tutulan = self.tut.is_some_and(|t| t.0 == i);
                    let p = if tutulan { ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("tut"))) } else { ui.painter().clone() };
                    let z = renk(self.l[i].renk);
                    p.rect_filled(q, 9.0, if c.hovered() || tutulan { z.gamma_multiply(1.0) } else { z });
                    let yz = ton::ustunde(z);
                    let ky = &self.l[i];
                    let g = kisalt(&p, &ky.ad, kalin(14.0), yz, SOL - 46.0);
                    p.galley(q.min + vec2(12.0, 6.0), g, yz);
                    p.text(q.min + vec2(12.0, 25.0), Align2::LEFT_TOP, ikif!("{} satır", "{} rows", sayi(ky.satirlar.len() as f64, 0)), yazi(12.5), yz);
                    c.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &ky.ad));
                    let x = Rect::from_center_size(pos2(q.right() - 18.0, q.center().y), vec2(26.0, 30.0));
                    let cx = ui.interact(x, c.id.with("x"), Sense::click());
                    if cx.hovered() {
                        p.rect_filled(x, 6.0, yz.gamma_multiply(0.18));
                    }
                    p.text(x.center(), Align2::CENTER_CENTER, ikon::KAPAT, tema::simge_yazi(10.0), yz);
                    cx.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ikif!("{} çıkar", "Remove {}", ky.ad)));
                    if cx.clicked() {
                        is = Some((usize::MAX, i));
                    } else if c.clicked() {
                        self.git = self.s.aralik.get(i).map(|a| a.0);
                    }
                    c.context_menu(|ui| {
                        let b = self.l[i].baslikli();
                        if tema::menu_satiri(ui, "\u{E8E3}", if b { iki("İlk satır başlık değil, veri", "First row is data, not headers") } else { iki("İlk satır başlık", "First row is headers") }, false).clicked() {
                            self.l[i] = Arc::new(self.l[i].baslik_cevir());
                            self.kirli = true;
                            ui.close_menu();
                        }
                        if tema::menu_satiri(ui, "\u{E838}", iki("Klasörde göster", "Show in folder"), false).clicked() {
                            dosya::goster(&self.l[i].yol);
                            ui.close_menu();
                        }
                    });
                }
            });
        });
        match is {
            Some((usize::MAX, i)) => self.cikar(k, Some(i)),
            Some((h, i)) => {
                self.tut = None;
                if h != i {
                    let k = self.l.remove(i);
                    self.l.insert(h, k);
                    self.kirli = true;
                }
            }
            None => {}
        }
        yerler
    }

    /// Kartlardan tablonun kenarındaki haritaya akan şeritler.
    fn seritler(&self, ui: &Ui, kart: &[Rect], alan: Rect, harita: Rect) -> Vec<Rect> {
        let top: usize = self.s.satir.len().max(1);
        let mut m = Mesh::default();
        let mut l = vec![];
        let mut y = harita.top();
        for (i, q) in kart.iter().enumerate() {
            let n = self.s.aralik.get(i).map_or(0, |a| a.1);
            let b = harita.height() * n as f32 / top as f32;
            let h = Rect::from_min_size(pos2(harita.left(), y), vec2(harita.width(), b));
            l.push(h);
            y += b;
            let z = renk(self.l[i].renk);
            m.add_colored_rect(h, z);
            // Kaydırılıp görünmeyen kartın şeridi kenardan çıkar.
            let (a1, a2) = ((q.top() + 6.0).clamp(alan.top(), alan.bottom()), (q.bottom() - 6.0).clamp(alan.top(), alan.bottom()));
            if n == 0 {
                continue;
            }
            let c = z.gamma_multiply(0.5);
            let ilk = m.vertices.len() as u32;
            const N: u32 = 24;
            for s in 0..=N {
                let t = s as f32 / N as f32;
                let e = t * t * (3.0 - 2.0 * t);
                let x = q.right() - 1.0 + (harita.left() - q.right() + 1.0) * t;
                m.colored_vertex(pos2(x, a1 + (h.top() - a1) * e), c);
                m.colored_vertex(pos2(x, a2 + (h.bottom() - a2) * e), c);
                if s < N {
                    let v = ilk + s * 2;
                    m.add_triangle(v, v + 1, v + 2);
                    m.add_triangle(v + 1, v + 3, v + 2);
                }
            }
        }
        ui.painter().with_clip_rect(alan).add(Shape::mesh(m));
        l
    }

    fn tablo_ciz(&mut self, ui: &mut Ui, r: Rect) {
        let s = self.s.clone();
        let (n, m) = (s.satir.len(), s.sutun.len());
        // Sütun eni: başlık ve ilk satırlar.
        let kay = self.d.kaynak;
        let enler: Vec<f32> = (0..m)
            .map(|j| {
                let uz = (0..n.min(60)).chain((0..s.aralik.len()).flat_map(|i| s.aralik[i].0..(s.aralik[i].0 + 5).min(n))).map(|i| s.huc(&self.l, i, j).metin().chars().count()).max().unwrap_or(0);
                (uz as f32 * 7.6).max(s.sutun[j].ad.chars().count() as f32 * 8.4 + 26.0).clamp(64.0, 300.0) + 20.0
            })
            .chain(kay.then_some(170.0))
            .collect();
        let sol = 54.0;
        let en: f32 = enler.iter().sum::<f32>() + sol;
        let p = ui.painter().clone();
        for i in 1..5 {
            p.rect_filled(r.expand(i as f32 * 1.5).translate(vec2(0.0, 2.0)), 9.0, Color32::from_black_alpha(7));
        }
        p.rect_filled(r, 8.0, ton::kart());
        let govde = Rect::from_min_max(r.min + vec2(0.0, BASLIK), r.max);
        let mut kx = 0.0;
        let mut is: Option<(String, Option<String>)> = None;
        ui.allocate_new_ui(UiBuilder::new().max_rect(govde), |ui| {
            let mut a = ScrollArea::both().id_salt("tablo").auto_shrink(false);
            if let Some(g) = self.git.take() {
                a = a.vertical_scroll_offset(g as f32 * SATIR);
            }
            let o = a.show_viewport(ui, |ui, vp| {
                ui.set_min_size(vec2(en, n as f32 * SATIR));
                let bas = ui.clip_rect().min;
                let ilk = (vp.top() / SATIR) as usize;
                let son = ((vp.bottom() / SATIR).ceil() as usize).min(n);
                let p = ui.painter();
                for i in ilk..son {
                    let y = bas.y + (i as f64 * SATIR as f64 - vp.top() as f64) as f32;
                    let ky = s.satir[i].0 as usize;
                    p.rect_filled(Rect::from_min_size(pos2(bas.x, y), vec2(4.0, SATIR)), 0.0, renk(self.l[ky].renk));
                    p.hline(bas.x + 4.0..=bas.x + vp.width(), y + SATIR, Stroke::new(1.0_f32, ton::kenar().gamma_multiply(0.45)));
                    p.text(pos2(bas.x + 44.0 - vp.left(), y + SATIR / 2.0), Align2::RIGHT_CENTER, i + 1, ince(11.5), ton::sonuk());
                    let mut x = bas.x + sol - vp.left();
                    for (j, e) in enler.iter().enumerate() {
                        if x < bas.x + vp.width() && x + e > bas.x {
                            let (m, sag) = if j < m {
                                let h = s.huc(&self.l, i, j);
                                (h.metin().replace(['\n', '\r'], " "), matches!(h, Huc::Sayi(_)))
                            } else {
                                (self.l[ky].ad.clone(), false)
                            };
                            if !m.is_empty() {
                                let g = kisalt(p, &m, yazi(13.5), ton::yazi(), e - 14.0);
                                let gx = if sag { x + e - 14.0 - g.size().x } else { x };
                                p.galley(pos2(gx, y + (SATIR - g.size().y) / 2.0), g, ton::yazi());
                            }
                        }
                        x += e;
                    }
                }
            });
            kx = o.state.offset.x;
        });
        // Başlık yatay kaydırmayla birlikte gider, dikeyde durur.
        let b = Rect::from_min_size(r.min, vec2(r.width(), BASLIK));
        p.rect_filled(b, Rounding { nw: 8.0, ne: 8.0, ..Default::default() }, ton::yan());
        let bp = p.with_clip_rect(b.with_min_x(b.left() + sol - 6.0));
        let kc = self.l.len();
        let mut x = b.left() + sol - kx;
        for (j, e) in enler.iter().enumerate() {
            let q = Rect::from_min_size(pos2(x - 6.0, b.top() + 3.0), vec2(e - 2.0, BASLIK - 6.0));
            x += e;
            let gor = q.intersect(bp.clip_rect());
            if gor.width() < 4.0 {
                continue;
            }
            if j == m {
                bp.text(pos2(q.left() + 6.0, q.center().y), Align2::LEFT_CENTER, iki("Dosya", "File"), kalin(13.5), ton::sonuk());
                continue;
            }
            let su = &s.sutun[j];
            let var = su.yer.iter().flatten().count();
            let c = ui.interact(gor, Id::new(("sutun", &su.anahtar)), Sense::click());
            if c.hovered() {
                bp.rect_filled(q, 6.0, ton::kenar().gamma_multiply(0.6));
            }
            let g = kisalt(&bp, &su.ad, kalin(13.5), ton::yazi(), e - 26.0);
            let eksik = var < kc;
            bp.galley(pos2(q.left() + 6.0, if eksik { q.top() + 2.0 } else { q.center().y - g.size().y / 2.0 }), g, ton::yazi());
            if eksik {
                bp.text(pos2(q.left() + 6.0, q.bottom() - 2.0), Align2::LEFT_BOTTOM, ikif!("{var}/{kc} dosyada", "in {var} of {kc}"), yazi(11.5), ton::okunur(Color32::from_rgb(190, 60, 40), ton::yan(), 4.5));
            }
            bp.text(pos2(q.right() - 9.0, q.center().y), Align2::CENTER_CENTER, "\u{E70D}", tema::simge_yazi(9.0), ton::sonuk());
            c.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ikif!("Sütun: {}", "Column: {}", su.ad)));
            let id = c.id.with("menu");
            if c.clicked() {
                ui.memory_mut(|m| m.toggle_popup(id));
            }
            egui::popup_below_widget(ui, id, &c, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                ui.set_width(216.0);
                if self.kural.es.values().any(|v| *v == su.anahtar) && tema::menu_satiri(ui, "\u{E8C6}", iki("Birleşen sütunları ayır", "Split joined columns"), false).clicked() {
                    is = Some((su.anahtar.clone(), Some(String::new())));
                }
                if m > 1 && tema::menu_satiri(ui, ikon::SIL, iki("Bu sütunu alma", "Leave this column out"), false).clicked() {
                    is = Some((su.anahtar.clone(), None));
                }
                // Aynı dosyada yan yana duran iki sütun aynı şey değildir; önerilmez.
                let l: Vec<_> = s.sutun.iter().filter(|o| o.anahtar != su.anahtar && !o.yer.iter().zip(&su.yer).any(|(a, b)| a.is_some() && b.is_some())).collect();
                if !l.is_empty() {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(iki("Aynısı şu sütun:", "Same as this column:")).font(yazi(12.5)).color(ton::sonuk()));
                    ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                        for o in l {
                            if tema::menu_satiri(ui, "\u{E71B}", &o.ad, false).clicked() {
                                is = Some((su.anahtar.clone(), Some(o.anahtar.clone())));
                            }
                        }
                    });
                }
            });
        }
        if let Some((a, h)) = is {
            match h {
                None => {
                    self.kural.gizli.insert(a);
                }
                Some(h) if h.is_empty() => self.kural.es.retain(|_, v| *v != a),
                Some(h) => {
                    // Önce gelen sütunun adı kalır.
                    let yer = |x: &str| s.sutun.iter().position(|s| s.anahtar == x);
                    let (a, h) = if yer(&a) < yer(&h) { (h, a) } else { (a, h) };
                    for v in self.kural.es.values_mut().filter(|v| **v == a) {
                        *v = h.clone();
                    }
                    self.kural.es.insert(a, h);
                }
            }
            self.kirli = true;
        }
    }

    fn alt(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) {
        let n = self.s.satir.len();
        ui.allocate_new_ui(UiBuilder::new().max_rect(r).layout(Layout::right_to_left(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 9.0;
            let bos = self.yaz.is_some() || self.kur.is_some() || self.kirli || n == 0;
            let fazla = n + 1 > tablo::EN_COK;
            ui.add_enabled_ui(!bos, |ui| {
                if tema::dugme(ui, ikon::KAYDET, if self.yaz.is_some() { iki("Kaydediliyor", "Saving") } else { iki("Excel'e kaydet", "Save as Excel") }, Tur::Ana, 46.0, 190.0).clicked() {
                    if fazla {
                        k.soyle(iki("Excel bir sayfada 1.048.576 satırdan fazlasını almaz. CSV olarak kaydet.", "Excel can't hold more than 1,048,576 rows on a sheet. Save as CSV instead."));
                    } else {
                        self.yer = Some(k.kaydet_yeri(iki("Birleşik tabloyu kaydet", "Save the merged table"), iki("Birleşik tablo.xlsx", "Merged table.xlsx"), "Excel", "xlsx"));
                    }
                }
                if tema::dugme(ui, "", "CSV", Tur::Yan, 46.0, 70.0).clicked() {
                    self.yer = Some(k.kaydet_yeri(iki("Birleşik tabloyu kaydet", "Save the merged table"), iki("Birleşik tablo.csv", "Merged table.csv"), "CSV", "csv"));
                }
            });
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.vertical(|ui| {
                    ui.add_space(3.0);
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let (rn, sn) = (sayi(n as f64, 0), self.s.sutun.len());
                    ui.label(egui::RichText::new(if self.d.kaynak { ikif!("{rn} satır, {} sütun", "{rn} rows, {} columns", sn + 1) } else { ikif!("{rn} satır, {sn} sütun", "{rn} rows, {sn} columns") }).font(kalin(16.0)).color(ton::yazi()));
                    let mut l = vec![];
                    if self.s.toplam > 0 {
                        l.push(ikif!("{} toplam satırı alınmadı", "{} total rows left out", self.s.toplam));
                    }
                    if self.s.cift > 0 {
                        l.push(ikif!("{} aynı satır alınmadı", "{} duplicate rows left out", sayi(self.s.cift as f64, 0)));
                    }
                    if !l.is_empty() {
                        ui.label(egui::RichText::new(l.join(", ")).font(yazi(13.0)).color(ton::sonuk()));
                    }
                });
            });
        });
    }
}

impl Uygulama for Program {
    fn her_kare(&mut self, k: &mut Kabuk) {
        self.d.tik(&k.ctx);
        if k.cevap(1) {
            if let Some((l, r)) = self.silinen.take() {
                self.l = l;
                self.kural = r;
                self.kirli = true;
            }
        }
        if k.cevap(2) {
            if let Some(y) = &self.cikti {
                dosya::ac(y);
            }
        }
        let b = k.birakilan();
        if !b.is_empty() {
            self.dosyalar(k, b, false);
        }
        if let Some(l) = bitti(&mut self.sec, &k.ctx).filter(|l| !l.is_empty()) {
            self.dosyalar(k, l, false);
        }
        if let Some((l, h, yenile)) = bitti(&mut self.oku, &k.ctx) {
            if yenile {
                // Dışarıda değişen dosyanın kartı aynı yerde tazelenir.
                let n = l.len();
                for y in l {
                    if let Some(e) = self.l.iter_mut().find(|e| e.yol == y.yol && e.sayfa == y.sayfa) {
                        let b = e.baslikli();
                        let mut y = if y.baslikli() != b { y.baslik_cevir() } else { y };
                        y.renk = e.renk;
                        *e = Arc::new(y);
                    }
                }
                if n > 0 {
                    self.kirli = true;
                    k.soyle(iki("Dosyalar değişmiş, tablo yenilendi.", "Your files changed, so the table was refreshed."));
                }
            } else {
                let bastan = self.l.is_empty();
                self.kirli |= !l.is_empty();
                let mut l: Vec<_> = l.into_iter().map(Arc::new).collect();
                if bastan {
                    kat::sirala(&mut l);
                }
                for mut y in l {
                    // En az kullanılan renk
                    let r = (0..RENK.len()).min_by_key(|r| self.l.iter().filter(|k| k.renk == *r).count()).unwrap_or(0);
                    Arc::make_mut(&mut y).renk = r;
                    self.l.push(y);
                }
            }
            match h.len() {
                0 => {}
                1 => k.soyle(h[0].clone()),
                n => k.soyle(ikif!("{} Toplam {n} dosya alınamadı.", "{} {n} files couldn't be added.", h[0])),
            }
        }
        if self.kirli && self.kur.is_none() {
            self.kirli = false;
            let l = self.l.clone();
            let kural = Kural { tek: self.d.tek, toplamsiz: self.d.toplamsiz, ..self.kural.clone() };
            self.kur = Some(Is::basla(&k.ctx, move |p| (Sonuc::kur(&l, &kural, &|| p.durdu()), l)));
        }
        if let Some((s, l)) = bitti(&mut self.kur, &k.ctx) {
            // Bu arada liste değiştiyse sonuç eskidir; yenisi zaten sırada.
            if l.len() == self.l.len() && l.iter().zip(&self.l).all(|(a, b)| Arc::ptr_eq(a, b)) {
                self.s = Arc::new(s);
            }
        }
        if let Some(Some(y)) = bitti(&mut self.yer, &k.ctx) {
            if self.l.iter().any(|k| k.yol == y) {
                k.soyle(iki("Bu, birleştirdiğin dosyalardan biri. Başka bir ad seç.", "That is one of the files you are merging. Pick another name."));
            } else {
                self.kaydet(k, y);
            }
        }
        match bitti(&mut self.yaz, &k.ctx) {
            Some(Ok(y)) => {
                k.soyle_dugme(ikif!("{} kaydedildi.", "{} saved.", dosya::ad(&y)), iki("Aç", "Open"), 2);
                self.cikti = Some(y);
            }
            Some(Err(h)) => k.soyle(h),
            None => {}
        }
        // Pencereye dönünce Excel'de değişen dosyalar yeniden okunur.
        let onde = k.ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if onde && !self.onde && self.oku.is_none() {
            let mut y: Vec<PathBuf> = self.l.iter().filter(|k| zaman(&k.yol).is_some_and(|z| Some(z) != k.zaman)).map(|k| k.yol.clone()).collect();
            y.dedup();
            if !y.is_empty() {
                self.dosyalar(k, y, true);
            }
        }
        self.onde = onde;
    }
    fn dil_degisti(&mut self, _: &mut Kabuk) {
        self.kirli = !self.l.is_empty();
    }
    fn ciz(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let r = ui.max_rect();
        ui.painter().rect_filled(r, 0.0, ton::zemin());
        let ic = r.shrink2(vec2(24.0, 18.0));
        let ust = Rect::from_min_size(ic.min, vec2(ic.width(), 38.0));
        // Liste değişti ama yeni sonuç henüz yoksa eski sonuçla çizilmez.
        let hazir = self.s.aralik.len() == self.l.len() && !self.l.is_empty();
        ui.allocate_new_ui(UiBuilder::new().max_rect(ust).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 7.0;
            if !self.l.is_empty() {
                if tema::dugme(ui, ikon::EKLE, iki("Dosya ekle", "Add files"), Tur::Yan, 36.0, SOL - 43.0).clicked() {
                    self.sec = Some(k.sec(iki("Tabloları seç", "Choose tables"), (iki("Tablolar", "Tables"), tablo::SUZGEC), Neyi::Coklu));
                }
                if tema::ikon_dugme(ui, ikon::SIL, iki("Listeyi boşalt", "Clear the list"), Tur::Sade, 36.0, false).clicked() {
                    self.cikar(k, None);
                }
                ui.add_space(SERIT - 7.0);
                let mut v = (*self.d).clone();
                for (m, d) in [(iki("Toplam satırlarını alma", "Skip total rows"), &mut v.toplamsiz), (iki("Aynı satırı bir kez al", "Skip duplicate rows"), &mut v.tek), (iki("Dosya adını yaz", "Add file name"), &mut v.kaynak)] {
                    if kabuk::cip(ui, m, *d, 34.0).clicked() {
                        *d = !*d;
                    }
                }
                if (v.tek, v.toplamsiz, v.kaynak) != (self.d.tek, self.d.toplamsiz, self.d.kaynak) {
                    self.kirli |= (v.tek, v.toplamsiz) != (self.d.tek, self.d.toplamsiz);
                    *self.d.yaz() = v;
                }
                if !self.kural.gizli.is_empty() {
                    let n = self.kural.gizli.len();
                    if tema::dugme(ui, "\u{E7A7}", &ikif!("{n} sütunu geri getir", "Bring back {n}"), Tur::Sade, 34.0, 0.0).clicked() {
                        self.kural.gizli.clear();
                        self.kirli = true;
                    }
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| k.ayar_dugmesi(ui, 36.0));
        });
        if self.l.is_empty() {
            return self.bos_ekran(ui, k, ic);
        }
        let govde = Rect::from_min_max(pos2(ic.left(), ust.bottom() + 16.0), pos2(ic.right(), ic.bottom() - 62.0));
        let kart = self.kartlar(ui, k, Rect::from_min_size(govde.min, vec2(SOL + 12.0, govde.height() + 54.0)));
        let tb = Rect::from_min_max(pos2(govde.left() + SOL + SERIT, govde.top()), govde.max);
        if hazir && kart.len() == self.l.len() {
            let harita = Rect::from_min_max(pos2(tb.left() - 9.0, tb.top() + BASLIK), pos2(tb.left(), tb.bottom()));
            let alan = Rect::from_min_max(govde.min, pos2(tb.left(), ic.bottom()));
            let h = self.seritler(ui, &kart, alan, harita);
            for (i, h) in h.iter().enumerate() {
                let c = ui.interact(h.expand2(vec2(3.0, 0.0)), Id::new(("harita", i)), Sense::click());
                if c.clicked() {
                    self.git = Some(self.s.aralik[i].0);
                }
            }
            self.tablo_ciz(ui, tb);
        } else {
            ui.painter().rect_filled(tb, 8.0, ton::kart());
        }
        self.alt(ui, k, Rect::from_min_max(pos2(tb.left(), ic.bottom() - 50.0), ic.max));
        if self.oku.is_some() {
            self.okuyor(ui, tb);
        }
    }
    fn ayarlar(&mut self, _: &mut Ui, _: &mut Kabuk) {}
}
impl Program {
    fn okuyor(&self, ui: &mut Ui, r: Rect) {
        let Some(i) = &self.oku else { return };
        let q = Rect::from_center_size(r.center(), vec2(320.0, 84.0));
        ui.painter().rect_filled(q.expand(8.0), 14.0, ton::kart());
        ui.painter().rect_stroke(q.expand(8.0), 14.0, Stroke::new(1.0_f32, ton::kenar()));
        ui.allocate_new_ui(UiBuilder::new().max_rect(q.shrink(14.0)), |ui| {
            ui.label(egui::RichText::new(iki("Okunuyor", "Reading")).font(kalin(15.0)).color(ton::yazi()));
            let g = kisalt(ui.painter(), &i.pay.metin(), yazi(13.0), ton::sonuk(), 290.0);
            ui.label(g);
            ui.add_space(6.0);
            kabuk::ilerleme(ui, 292.0, i.pay.oran());
        });
    }
    fn bos_ekran(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) {
        // Örnek akış: ne yapacağı ilk bakışta belli olsun.
        let p = ui.painter().clone();
        let o = pos2(r.center().x, r.center().y - 70.0);
        let tb = Rect::from_min_size(o + vec2(20.0, -92.0), vec2(200.0, 184.0));
        let mut m = Mesh::default();
        for i in 0..4 {
            let q = Rect::from_min_size(o + vec2(-220.0, -88.0 + i as f32 * 46.0), vec2(110.0, 36.0));
            p.rect_filled(q, 8.0, renk(i));
            p.rect_filled(Rect::from_min_size(q.min + vec2(11.0, 10.0), vec2(58.0, 5.0)), 2.0, ton::ustunde(renk(i)).gamma_multiply(0.9));
            p.rect_filled(Rect::from_min_size(q.min + vec2(11.0, 21.0), vec2(34.0, 4.0)), 2.0, ton::ustunde(renk(i)).gamma_multiply(0.5));
            let (b1, b2) = (tb.top() + 26.0 + i as f32 * 39.5, tb.top() + 26.0 + (i + 1) as f32 * 39.5);
            let ilk = m.vertices.len() as u32;
            for s in 0..=20u32 {
                let t = s as f32 / 20.0;
                let e = t * t * (3.0 - 2.0 * t);
                let x = q.right() + (tb.left() - q.right()) * t;
                m.colored_vertex(pos2(x, q.top() + 6.0 + (b1 - q.top() - 6.0) * e), renk(i).gamma_multiply(0.45));
                m.colored_vertex(pos2(x, q.bottom() - 6.0 + (b2 - q.bottom() + 6.0) * e), renk(i).gamma_multiply(0.45));
                if s < 20 {
                    let v = ilk + s * 2;
                    m.add_triangle(v, v + 1, v + 2);
                    m.add_triangle(v + 1, v + 3, v + 2);
                }
            }
        }
        p.add(Shape::mesh(m));
        p.rect_filled(tb, 8.0, ton::kart());
        p.rect_filled(Rect::from_min_size(tb.min, vec2(tb.width(), 26.0)), Rounding { nw: 8.0, ne: 8.0, ..Default::default() }, ton::kenar());
        for i in 0..8 {
            let y = tb.top() + 26.0 + i as f32 * 19.75;
            p.rect_filled(Rect::from_min_size(pos2(tb.left(), y), vec2(5.0, 19.75)), 0.0, renk(i / 2));
            for (j, e) in [44.0, 58.0, 30.0].iter().enumerate() {
                p.rect_filled(Rect::from_min_size(pos2(tb.left() + 18.0 + j as f32 * 62.0, y + 7.5), vec2(e - (i * 7 % 14) as f32, 5.0)), 2.0, ton::kenar());
            }
        }
        p.text(pos2(o.x, o.y + 124.0), Align2::CENTER_TOP, iki("Excel dosyalarını buraya bırak", "Drop your Excel files here"), kalin(24.0), ton::yazi());
        p.text(pos2(o.x, o.y + 160.0), Align2::CENTER_TOP, iki("Aynı adlı sütunlar alt alta gelir, tek tablo olur.", "Columns with the same name line up and become one table."), yazi(15.0), ton::sonuk());
        let b = Rect::from_center_size(pos2(o.x, o.y + 218.0), vec2(200.0, 46.0));
        ui.allocate_new_ui(UiBuilder::new().max_rect(b), |ui| {
            if tema::dugme(ui, ikon::EKLE, iki("Dosyaları seç", "Choose files"), Tur::Ana, 46.0, 200.0).clicked() {
                self.sec = Some(k.sec(iki("Tabloları seç", "Choose tables"), (iki("Tablolar", "Tables"), tablo::SUZGEC), Neyi::Coklu));
            }
        });
        if self.oku.is_some() {
            self.okuyor(ui, r);
        }
    }
}