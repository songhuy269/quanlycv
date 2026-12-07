#![windows_subsystem = "windows"]
#![allow(deprecated)]
mod export;
mod model;
mod ral;
mod site;

use chrono::{Datelike, Duration, NaiveDate, Timelike};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use model::*;
use std::collections::{HashMap, HashSet};

fn c(r: Rgb) -> Color32 {
    Color32::from_rgb(r[0], r[1], r[2])
}
const LINE: Color32 = Color32::from_rgb(226, 229, 234);
const MUT: Color32 = Color32::from_rgb(107, 114, 128);
const TXT: Color32 = Color32::from_rgb(31, 35, 40);
const PRI: Color32 = Color32::from_rgb(26, 115, 232);
const OV: u64 = u64::MAX - 1; // tab Tổng quan của dự án
const SITE: u64 = u64::MAX - 2; // tab Nhật ký hiện trường
const PRI2: Color32 = Color32::from_rgb(232, 240, 254);

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Overview,
    Projects,
    Week,
    Calendar,
    People,
}

enum Edit {
    Task { t: Task, new: bool, repeat: u8, sel: Vec<u64> },
    Item { sec: u64, it: Item, new: bool, kind: Kind, quick: bool },
    Project { p: Project, new: bool },
    Person { p: Person, new: bool },
    Section { s: Section, new: bool },
    Report { pj: u64, r: site::Report, new: bool },
}

#[derive(Clone, Copy, PartialEq)]
enum DK {
    Chip,
    CalMove,
    CalResize,
    GMove,
    GResize,
    Item,
    Proj,
}
struct Drag {
    k: DK,
    id: u64,
    off: Vec2,
    from_p: u64,
    from_d: NaiveDate,
}

enum Act {
    EditTask(u64),
    NewTask(u64, NaiveDate, Option<u32>),
    MoveTask { id: u64, person: u64, date: NaiveDate, copy: bool, from_p: u64, from_d: NaiveDate },
    TaskTime { id: u64, date: NaiveDate, start: u32, from_d: NaiveDate },
    TaskHours { id: u64, h: f32 },
    EditItem(u64),
    ShiftItem { id: u64, ds: i64, de: i64 },
    GoProject(u64),
    DoneItem(u64),
    MoveItem { id: u64, to: DropT },
}

#[derive(Clone, Copy, PartialEq)]
enum DropT {
    Sec(u64),
    Proj(u64),
    Before(u64),
    ProjBefore(u64),
    ProjAfter(u64),
}

enum GRow {
    Group(String),
    Item { id: u64, label: String, color: Rgb, sub: String },
}

struct App {
    d: Data,
    dirty: bool,
    tab: Tab,
    week: NaiveDate,
    cal_person: u64,
    cur_proj: u64,
    cur_sec: u64, // 0 = tab Tiến độ
    edit: Option<Edit>,
    del_armed: bool,
    drag: Option<Drag>,
    acts: Vec<Act>,
    tex: HashMap<String, Option<egui::TextureHandle>>,
    msg: Option<(String, f64)>,
    gantt_init: HashSet<String>,
    now: f64,
    site_period: site::Period,
    site_day: NaiveDate,
    undo: Vec<Data>,
    redo: Vec<Data>,
    snap: Data, // trạng thái đã lưu gần nhất
    drops: Vec<(Rect, DropT)>,
    acts_later: Vec<Act>,
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let cands = ["C:\\Windows\\Fonts\\segoeui.ttf", "C:\\Windows\\Fonts\\arial.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"];
    let bolds = ["C:\\Windows\\Fonts\\segoeuib.ttf", "C:\\Windows\\Fonts\\arialbd.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"];
    if let Some(b) = cands.iter().find_map(|p| std::fs::read(p).ok()) {
        fonts.font_data.insert("vn".into(), std::sync::Arc::new(egui::FontData::from_owned(b)));
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "vn".into());
        fonts.families.entry(egui::FontFamily::Monospace).or_default().push("vn".into());
    }
    if let Some(b) = bolds.iter().find_map(|p| std::fs::read(p).ok()) {
        fonts.font_data.insert("vnb".into(), std::sync::Arc::new(egui::FontData::from_owned(b)));
        fonts.families.insert(egui::FontFamily::Name("bold".into()), vec!["vnb".into(), "vn".into()]);
    } else {
        let p = fonts.families[&egui::FontFamily::Proportional].clone();
        fonts.families.insert(egui::FontFamily::Name("bold".into()), p);
    }
    ctx.set_fonts(fonts);
}
fn fb(s: f32) -> FontId {
    FontId::new(s, egui::FontFamily::Name("bold".into()))
}
fn fp(s: f32) -> FontId {
    FontId::proportional(s)
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        log("Tạo cửa sổ OK");
        setup_fonts(&cc.egui_ctx);
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        cc.egui_ctx.all_styles_mut(|s| {
            s.spacing.item_spacing = Vec2::new(8.0, 6.0);
            s.interaction.selectable_labels = false;
            s.spacing.button_padding = Vec2::new(10.0, 5.0);
            s.text_styles.insert(egui::TextStyle::Body, fp(14.5));
            s.text_styles.insert(egui::TextStyle::Button, fp(14.5));
            s.text_styles.insert(egui::TextStyle::Heading, fb(19.0));
        });
        let d = model::load();
        if !model::data_file().exists() {
            let _ = model::save(&d);
        }
        let mut a = App {
            undo: vec![], redo: vec![], snap: d.clone(), now: 0.0, site_period: site::Period::Week, site_day: today(),
            cur_proj: d.projects.first().map(|p| p.id).unwrap_or(0),
            d, dirty: false, tab: Tab::Week, week: monday(today()), cal_person: 0, cur_sec: u64::MAX,
            edit: None, del_armed: false, drag: None, acts: vec![], tex: HashMap::new(), msg: None, gantt_init: HashSet::new(), drops: vec![], acts_later: vec![],
        };
        a.fix_sec();
        a
    }
    fn toast(&mut self, ctx: &egui::Context, s: impl Into<String>) {
        self.msg = Some((s.into(), ctx.input(|i| i.time) + 3.0));
    }
    fn fix_sec(&mut self) {
        if self.d.project(self.cur_proj).is_none() {
            self.cur_proj = self.d.projects.first().map(|p| p.id).unwrap_or(0);
        }
        if let Some(p) = self.d.project(self.cur_proj) {
            if self.cur_sec != 0 && self.cur_sec != OV && self.cur_sec != SITE && !p.sections.iter().any(|s| s.id == self.cur_sec) {
                self.cur_sec = OV;
            }
        }
    }
    fn item_mut(&mut self, id: u64) -> Option<&mut Item> {
        self.d.projects.iter_mut().flat_map(|p| p.sections.iter_mut()).flat_map(|s| s.items.iter_mut()).find(|i| i.id == id)
    }
    fn item_loc(&self, id: u64) -> Option<(u64, Kind)> {
        for p in &self.d.projects {
            for s in &p.sections {
                if s.items.iter().any(|i| i.id == id) {
                    return Some((s.id, s.kind));
                }
            }
        }
        None
    }
    fn texture(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
        if name.is_empty() {
            return None;
        }
        self.tex
            .entry(name.to_string())
            .or_insert_with(|| {
                let img = image::open(img_dir().join(name)).ok()?.thumbnail(360, 360).to_rgba8();
                let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img);
                Some(ctx.load_texture(name, ci, Default::default()))
            })
            .clone()
    }

    fn texture_at(&mut self, ctx: &egui::Context, path: &std::path::Path) -> Option<egui::TextureHandle> {
        let key = path.to_string_lossy().to_string();
        self.tex
            .entry(key.clone())
            .or_insert_with(|| {
                let img = image::open(path).ok()?.thumbnail(240, 240).to_rgba8();
                let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img);
                Some(ctx.load_texture(key, ci, Default::default()))
            })
            .clone()
    }
    /// Phần "Kết quả công việc" trong hộp thoại đầu việc
    fn result_ui(&mut self, ui: &mut egui::Ui, it: &mut Item, dir: &std::path::Path, pasted: Vec<std::sync::Arc<egui::ColorImage>>, dropped: Vec<std::path::PathBuf>) {
        let ctx = ui.ctx().clone();
        let stamp = || chrono::Local::now().format("%Y%m%d_%H%M%S%3f").to_string();
        let save_img = |img: &egui::ColorImage| -> Option<String> {
            let _ = std::fs::create_dir_all(dir);
            let [w, h] = img.size();
            let raw: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
            let buf = image::RgbaImage::from_raw(w as u32, h as u32, raw)?;
            let name = format!("anh_ket_qua_{}.png", stamp());
            buf.save(dir.join(&name)).ok()?;
            Some(name)
        };
        let copy_in = |src: &std::path::Path| copy_into(dir, src);
        for img in pasted {
            if let Some(n) = save_img(&img) { it.result_imgs.push(n); }
        }
        for f in dropped {
            let is_img = f.extension().and_then(|e| e.to_str()).is_some_and(|e| ["png", "jpg", "jpeg", "bmp", "gif", "webp"].contains(&e.to_lowercase().as_str()));
            if let Some(n) = copy_in(&f) {
                if is_img { it.result_imgs.push(n); } else if !it.result_files.contains(&n) { it.result_files.push(n); }
            }
        }
        ui.add_space(10.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Kết quả công việc").font(fb(15.5)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Mở thư mục kết quả").on_hover_text(dir.display().to_string()).clicked() {
                    let _ = std::fs::create_dir_all(dir);
                    open_path(dir);
                }
            });
        });
        ui.add(egui::TextEdit::multiline(&mut it.result).desired_rows(3).desired_width(f32::INFINITY)
            .hint_text("Nội dung kết quả: đã làm gì, số liệu, vướng mắc…"));
        // ảnh
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(format!("Hình ảnh ({})", it.result_imgs.len())).color(MUT));
            if ui.button("Dán ảnh (Ctrl+V)").clicked() {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    match cb.get_image() {
                        Ok(im) => {
                            let ci = egui::ColorImage::from_rgba_unmultiplied([im.width, im.height], &im.bytes);
                            if let Some(n) = save_img(&ci) { it.result_imgs.push(n); }
                        }
                        Err(_) => self.msg = Some(("Bộ nhớ tạm không có ảnh — hãy chụp màn hình hoặc Copy ảnh trước".into(), self.now + 3.0)),
                    }
                }
            }
            if ui.button("Chọn ảnh…").clicked() {
                if let Some(fs) = rfd::FileDialog::new().add_filter("Ảnh", &["png", "jpg", "jpeg", "bmp", "gif", "webp"]).pick_files() {
                    for f in fs { if let Some(n) = copy_in(&f) { it.result_imgs.push(n); } }
                }
            }
        });
        let mut rm_img = None;
        ui.horizontal_wrapped(|ui| {
            for (k, n) in it.result_imgs.iter().enumerate() {
                let path = dir.join(n);
                let (r, resp) = ui.allocate_exact_size(Vec2::new(120.0, 90.0), Sense::click());
                let p = ui.painter_at(r);
                p.rect_filled(r, 6.0, Color32::from_rgb(240, 242, 245));
                if let Some(t) = self.texture_at(&ctx, &path) {
                    let sz = t.size_vec2();
                    let k2 = (r.width() / sz.x).min(r.height() / sz.y);
                    let ir = Rect::from_center_size(r.center(), sz * k2);
                    p.image(t.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                } else {
                    p.text(r.center(), Align2::CENTER_CENTER, "(thiếu ảnh)", fp(12.0), MUT);
                }
                p.rect_stroke(r, 6.0, Stroke::new(if resp.hovered() { 2.0 } else { 1.0 }, if resp.hovered() { PRI } else { LINE }), StrokeKind::Inside);
                let xr = Rect::from_min_size(Pos2::new(r.max.x - 22.0, r.min.y + 2.0), Vec2::splat(20.0));
                let xresp = ui.interact(xr, Id::new(("rmimg", k, n.as_str())), Sense::click());
                p.rect_filled(xr, 10.0, Color32::from_black_alpha(if xresp.hovered() { 200 } else { 120 }));
                p.text(xr.center(), Align2::CENTER_CENTER, "x", fb(12.0), Color32::WHITE);
                if xresp.clicked() { rm_img = Some(k); } else if resp.on_hover_text(format!("{n}\nBấm để mở ảnh")).clicked() { open_path(&path); }
            }
        });
        if let Some(k) = rm_img { it.result_imgs.remove(k); }
        // file
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(format!("File kết quả ({})", it.result_files.len())).color(MUT));
            ui.label(egui::RichText::new("(kéo thả file vào cửa sổ cũng được)").color(MUT).size(12.0));
            if ui.button("Đính kèm file…").clicked() {
                if let Some(fs) = rfd::FileDialog::new().pick_files() {
                    for f in fs { if let Some(n) = copy_in(&f) { if !it.result_files.contains(&n) { it.result_files.push(n); } } }
                }
            }
        });
        let mut rm_file = None;
        for (k, n) in it.result_files.iter().enumerate() {
            ui.horizontal(|ui| {
                let path = dir.join(n);
                let exists = path.exists();
                if ui.link(egui::RichText::new(n).color(if exists { PRI } else { MUT })).on_hover_text(if exists { "Bấm để mở file" } else { "Không tìm thấy file trong thư mục kết quả" }).clicked() && exists {
                    open_path(&path);
                }
                if ui.small_button("x").on_hover_text("Bỏ khỏi danh sách (file vẫn còn trong thư mục)").clicked() { rm_file = Some(k); }
            });
        }
        if let Some(k) = rm_file { it.result_files.remove(k); }
        ui.label(egui::RichText::new(format!("Ảnh và file được lưu tại: {}", dir.display())).color(MUT).size(12.0));
    }

    // ================= Áp dụng hành động =================
    fn apply(&mut self) {
        let mut todo = std::mem::take(&mut self.acts);
        loop {
        for a in std::mem::take(&mut todo) {
            match a {
                Act::EditTask(id) if self.item_loc(id).is_some() => self.acts_later.push(Act::EditItem(id)),
                Act::EditTask(id) => {
                    if let Some(t) = self.d.tasks.iter().find(|t| t.id == id) {
                        self.open(Edit::Task { sel: if t.person != 0 { vec![t.person] } else { vec![] }, t: t.clone(), new: false, repeat: 0 });
                    }
                }
                Act::NewTask(p, d, s) => {
                    let t = Task { person: p, date: d, start_min: s, hours: if s.is_some() { 1.0 } else { 0.0 }, ..Default::default() };
                    self.open(Edit::Task { sel: if t.person != 0 { vec![t.person] } else { vec![] }, t, new: true, repeat: 0 });
                }
                Act::MoveTask { id, person, date, copy, from_p, from_d } => {
                    if let Some(it) = self.item_mut(id) {
                        let dd = (date - from_d).num_days();
                        if let Some(s) = it.start {
                            it.start = Some(s + Duration::days(dd));
                            it.end = Some(it.end.unwrap_or(s) + Duration::days(dd));
                        }
                        if person != from_p {
                            it.assignees.retain(|x| *x != from_p && *x != person);
                            if person != 0 { it.assignees.push(person); }
                            it.assignee = it.assignees.first().copied().unwrap_or(0);
                        }
                        self.dirty = true;
                    } else if let Some(i) = self.d.tasks.iter().position(|t| t.id == id) {
                        let idx = if copy {
                            let mut t = self.d.tasks[i].clone();
                            t.id = self.d.nid();
                            self.d.tasks.push(t);
                            self.d.tasks.len() - 1
                        } else {
                            i
                        };
                        self.d.tasks[idx].person = person;
                        self.d.tasks[idx].date = date;
                        self.dirty = true;
                    }
                }
                Act::TaskTime { id, date, start, from_d } => {
                    if let Some(it) = self.item_mut(id) {
                        let dd = (date - from_d).num_days();
                        if let Some(s) = it.start {
                            it.start = Some(s + Duration::days(dd));
                            it.end = Some(it.end.unwrap_or(s) + Duration::days(dd));
                        }
                        it.start_min = Some(start);
                        self.dirty = true;
                    } else if let Some(t) = self.d.tasks.iter_mut().find(|t| t.id == id) {
                        t.date = date;
                        t.start_min = Some(start);
                        self.dirty = true;
                    }
                }
                Act::TaskHours { id, h } => {
                    if let Some(it) = self.item_mut(id) {
                        it.hours = h;
                        self.dirty = true;
                    } else if let Some(t) = self.d.tasks.iter_mut().find(|t| t.id == id) {
                        t.hours = h;
                        self.dirty = true;
                    }
                }
                Act::EditItem(id) => {
                    if let Some((sec, kind)) = self.item_loc(id) {
                        let it = self.item_mut(id).unwrap().clone();
                        self.open(Edit::Item { sec, it, new: false, kind, quick: false });
                    }
                }
                Act::ShiftItem { id, ds, de } => {
                    if let Some(i) = self.item_mut(id) {
                        if let Some(s) = i.start {
                            let e = i.end.unwrap_or(s);
                            let ns = s + Duration::days(ds);
                            let ne = (e + Duration::days(de)).max(ns);
                            i.start = Some(ns);
                            i.end = Some(ne);
                        }
                        self.dirty = true;
                    }
                }
                Act::MoveItem { id, to } => self.move_item(id, to),
                Act::DoneItem(id) => {
                    if let Some(i) = self.item_mut(id) {
                        i.status = Status::Done;
                        i.progress = 100.0;
                        let t = i.title.clone();
                        self.dirty = true;
                        self.msg = Some((format!("Đã hoàn thành: {t}  (Ctrl+Z để hoàn tác)"), self.now + 4.0));
                    }
                }
                Act::GoProject(id) => {
                    self.cur_proj = id;
                    self.cur_sec = u64::MAX;
                    self.tab = Tab::Projects;
                    self.fix_sec();
                }
            }
        }
        todo = std::mem::take(&mut self.acts_later);
        if todo.is_empty() { break; }
        }
    }
    fn move_item(&mut self, id: u64, to: DropT) {
        if to == DropT::Before(id) {
            return;
        }
        // vị trí hiện tại
        let Some((src_sec, kind)) = self.item_loc(id) else { return };
        let src_title = self.d.projects.iter().flat_map(|p| &p.sections).find(|s| s.id == src_sec).map(|s| s.title.clone()).unwrap_or_default();
        // xác định hạng mục đích + vị trí chèn
        let (dst_sec, pos_before) = match to {
            DropT::ProjBefore(_) | DropT::ProjAfter(_) => return,
            DropT::Sec(sid) => (sid, None),
            DropT::Before(other) => match self.item_loc(other) {
                Some((sid, _)) => (sid, Some(other)),
                None => return,
            },
            DropT::Proj(pid) => {
                let Some(p) = self.d.projects.iter().find(|p| p.id == pid) else { return };
                let found = p.sections.iter().find(|s| s.kind == kind && s.title == src_title).or_else(|| p.sections.iter().find(|s| s.kind == kind)).map(|s| s.id);
                match found {
                    Some(sid) => (sid, None),
                    None => {
                        let nid = self.d.nid();
                        let p = self.d.projects.iter_mut().find(|p| p.id == pid).unwrap();
                        p.sections.push(Section { id: nid, title: src_title.clone(), kind, items: vec![], files: vec![] });
                        (nid, None)
                    }
                }
            }
        };
        let dst_kind = self.d.projects.iter().flat_map(|p| &p.sections).find(|s| s.id == dst_sec).map(|s| s.kind);
        if dst_kind != Some(kind) || (dst_sec == src_sec && pos_before.is_none()) {
            return;
        }
        let mut item = None;
        for s in self.d.projects.iter_mut().flat_map(|p| p.sections.iter_mut()) {
            if let Some(i) = s.items.iter().position(|x| x.id == id) {
                item = Some(s.items.remove(i));
            }
        }
        let Some(item) = item else { return };
        if let Some(s) = self.d.projects.iter_mut().flat_map(|p| p.sections.iter_mut()).find(|s| s.id == dst_sec) {
            let at = pos_before.and_then(|o| s.items.iter().position(|x| x.id == o)).unwrap_or(s.items.len());
            s.items.insert(at, item);
        }
        // đổi việc chung của lịch tuần sang dự án mới nếu chuyển dự án
        self.dirty = true;
    }
    /// Công việc lịch + đầu việc dự án (theo người phụ trách, mỗi ngày từ Bắt đầu tới Kết thúc) trong khoảng [a, b].
    fn entries(&self, a: NaiveDate, b: NaiveDate) -> (Vec<Task>, HashSet<u64>) {
        let mut v: Vec<Task> = self.d.tasks.iter().filter(|t| t.date >= a && t.date <= b).cloned().collect();
        let mut items = HashSet::new();
        for p in &self.d.projects {
            for s in p.sections.iter().filter(|s| s.kind == Kind::List) {
                for i in &s.items {
                    let Some(st) = i.start else { continue };
                    let en = i.end.unwrap_or(st).max(st);
                    if en < a || st > b { continue; }
                    items.insert(i.id);
                    let who: Vec<u64> = if i.assignees.is_empty() { vec![0] } else { i.assignees.clone() };
                    let mut d = st.max(a);
                    while d <= en.min(b) {
                        for w in &who {
                            v.push(Task { id: i.id, title: i.title.clone(), person: *w, project: p.id, date: d, start_min: i.start_min,
                                hours: i.hours, status: i.status, note: s.title.clone(), fields: vec![] });
                        }
                        d += Duration::days(1);
                    }
                }
            }
        }
        (v, items)
    }
    fn item_drag(&self) -> Option<u64> {
        self.drag.as_ref().filter(|d| d.k == DK::Item).map(|d| d.id)
    }
    fn open(&mut self, e: Edit) {
        self.edit = Some(e);
        self.del_armed = false;
    }

    // ================= Thanh điều hướng tuần =================
    fn week_nav(&mut self, ui: &mut egui::Ui) {
        if ui.button("‹ Tuần trước").clicked() {
            self.week -= Duration::days(7);
        }
        if ui.button("Hôm nay").clicked() {
            self.week = monday(today());
        }
        if ui.button("Tuần sau ›").clicked() {
            self.week += Duration::days(7);
        }
        let e = self.week + Duration::days(6);
        ui.label(egui::RichText::new(format!("{} – {}", dm(self.week), e.format("%d/%m/%Y"))).font(fb(18.0)));
    }

    // ================= Lịch tuần (người × ngày) =================
    fn week_view(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            self.week_nav(ui);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(egui::RichText::new("+ Công việc").color(Color32::WHITE)).fill(PRI)).clicked() {
                    let d = if (self.week..=self.week + Duration::days(6)).contains(&today()) { today() } else { self.week };
                    self.acts.push(Act::NewTask(0, d, None));
                }
                ui.label(egui::RichText::new("Kéo thẻ để chuyển ngày / người · giữ Ctrl khi thả để sao chép · nháy đúp ô trống để thêm").color(MUT));
            });
        });
        ui.add_space(6.0);
        let mut rows: Vec<(u64, String, Rgb)> = self.d.people.iter().map(|p| (p.id, p.name.clone(), p.color)).collect();
        rows.push((0, "Chưa giao".into(), [187, 187, 187]));
        let days: Vec<NaiveDate> = (0..7).map(|i| self.week + Duration::days(i)).collect();
        let td = today();
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            let lw = 150.0;
            let cw = ((ui.available_width() - lw) / 7.0).max(140.0);
            let (hh, ch) = (42.0, 42.0);
            let (ents, items) = self.entries(self.week, self.week + Duration::days(6));
            let tasks_of = |pid: u64, d: NaiveDate| {
                let mut v: Vec<&Task> = ents.iter().filter(|t| t.person == pid && t.date == d).collect();
                v.sort_by_key(|t| t.start_min.unwrap_or(9999));
                v
            };
            let heights: Vec<f32> = rows.iter().map(|(pid, _, _)| {
                let n = days.iter().map(|d| tasks_of(*pid, *d).len()).max().unwrap_or(0);
                (n as f32 * (ch + 4.0) + 30.0).max(92.0)
            }).collect();
            let total = Vec2::new(lw + cw * 7.0, hh + heights.iter().sum::<f32>());
            let (rect, _) = ui.allocate_exact_size(total, Sense::hover());
            let p = ui.painter_at(rect);
            let o = rect.min;
            p.rect_filled(rect, 6.0, Color32::WHITE);
            // tiêu đề
            p.rect_filled(Rect::from_min_size(o, Vec2::new(total.x, hh)), 0.0, Color32::from_rgb(250, 251, 252));
            p.text(o + Vec2::new(lw / 2.0, hh / 2.0), Align2::CENTER_CENTER, "Nhân sự", fb(14.0), TXT);
            for (i, d) in days.iter().enumerate() {
                let x = o.x + lw + cw * i as f32;
                let col = if *d == td { PRI } else { TXT };
                p.text(Pos2::new(x + cw / 2.0, o.y + 14.0), Align2::CENTER_CENTER, DOW[i], fb(14.0), col);
                p.text(Pos2::new(x + cw / 2.0, o.y + 30.0), Align2::CENTER_CENTER, dm(*d), fp(12.0), MUT);
            }
            let mut cells: Vec<(Rect, u64, NaiveDate)> = vec![];
            let mut y = o.y + hh;
            let dragging = self.drag.as_ref().filter(|d| d.k == DK::Chip).map(|d| (d.id, d.from_p, d.from_d));
            let mut ghost: Option<(String, Rgb)> = None;
            for ((pid, name, color), h) in rows.iter().zip(&heights) {
                let lr = Rect::from_min_size(Pos2::new(o.x, y), Vec2::new(lw, *h));
                p.rect_filled(lr, 0.0, Color32::from_rgb(250, 251, 252));
                p.circle_filled(Pos2::new(o.x + 16.0, y + h / 2.0), 5.0, c(*color));
                p.text(Pos2::new(o.x + 28.0, y + h / 2.0), Align2::LEFT_CENTER, name, fb(14.0), TXT);
                for (i, d) in days.iter().enumerate() {
                    let cr = Rect::from_min_size(Pos2::new(o.x + lw + cw * i as f32, y), Vec2::new(cw, *h));
                    cells.push((cr, *pid, *d));
                    if *d == td {
                        p.rect_filled(cr, 0.0, Color32::from_rgb(248, 251, 255));
                    }
                    let resp = ui.interact(cr, Id::new(("cell", *pid, *d)), Sense::click());
                    if resp.double_clicked() {
                        self.acts.push(Act::NewTask(*pid, *d, None));
                    }
                    let ts = tasks_of(*pid, *d);
                    let mut cy = y + 4.0;
                    let mut hrs = 0.0;
                    for t in ts {
                        hrs += t.hours;
                        let r = Rect::from_min_size(Pos2::new(cr.min.x + 4.0, cy), Vec2::new(cw - 8.0, ch));
                        cy += ch + 4.0;
                        let pc = self.d.person(t.person).map(|p| p.color).unwrap_or([150, 150, 150]);
                        let resp = ui.interact(r, Id::new(("chip", t.id, t.person, t.date)), Sense::click_and_drag());
                        let is_item = items.contains(&t.id);
                        let label = format!("{}{}", t.start_min.map(|m| hm(m) + " ").unwrap_or_default(), t.title);
                        if dragging == Some((t.id, t.person, t.date)) {
                            ghost = Some((label.clone(), pc));
                            p.rect_stroke(r, 5.0, Stroke::new(1.0, LINE), StrokeKind::Inside);
                            continue;
                        }
                        if resp.drag_started() {
                            self.drag = Some(Drag { k: DK::Chip, id: t.id, off: Vec2::ZERO, from_p: t.person, from_d: t.date });
                        }
                        if resp.clicked() {
                            self.acts.push(Act::EditTask(t.id));
                        }
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                        }
                        let bg = match (is_item, resp.hovered()) {
                            (true, false) => Color32::from_rgb(236, 242, 253),
                            (true, true) => Color32::from_rgb(222, 232, 251),
                            (false, false) => Color32::from_rgb(244, 246, 249),
                            (false, true) => Color32::from_rgb(234, 238, 244),
                        };
                        p.rect_filled(r, 5.0, bg);
                        p.rect_filled(Rect::from_min_size(r.min, Vec2::new(4.0, ch)), CornerRadius { nw: 5, sw: 5, ne: 0, se: 0 }, c(pc));
                        let done = t.status == Status::Done;
                        let tc = if done { MUT } else { TXT };
                        let pr = self.d.prname(t.project);
                        let sub = if is_item { format!("{} · {}", pr, t.note) } else { format!("{}{}", if t.hours > 0.0 { format!("{}h  ", t.hours) } else { String::new() }, pr) };
                        let cp = p.with_clip_rect(r.shrink(2.0));
                        let g = cp.layout_no_wrap(label, fp(13.0), tc);
                        let gw = g.size().x;
                        cp.galley(Pos2::new(r.min.x + 9.0, r.min.y + 4.0), g, tc);
                        if done {
                            let yy = r.min.y + 12.0;
                            cp.line_segment([Pos2::new(r.min.x + 9.0, yy), Pos2::new(r.min.x + 9.0 + gw, yy)], Stroke::new(1.0, MUT));
                        }
                        cp.text(Pos2::new(r.min.x + 9.0, r.min.y + 23.0), Align2::LEFT_TOP, sub, fp(11.5), MUT);
                        if resp.hovered() {
                            resp.on_hover_text(format!("{}\n{} · {}", t.title, t.status.vn(), self.d.prname(t.project)));
                        }
                    }
                    if hrs > 0.0 {
                        let warn = hrs > 8.0;
                        p.text(cr.right_bottom() - Vec2::new(6.0, 4.0), Align2::RIGHT_BOTTOM, format!("{}h{}", hrs, if warn { " (quá tải)" } else { "" }), fp(11.0), if warn { Color32::from_rgb(217, 48, 37) } else { MUT });
                    }
                }
                y += h;
            }
            // lưới
            for i in 0..=7 {
                let x = o.x + lw + cw * i as f32;
                p.line_segment([Pos2::new(x, o.y), Pos2::new(x, o.y + total.y)], Stroke::new(1.0, LINE));
            }
            let mut yy = o.y + hh;
            p.line_segment([Pos2::new(o.x, yy), Pos2::new(o.x + total.x, yy)], Stroke::new(1.0, LINE));
            for h in &heights {
                yy += h;
                p.line_segment([Pos2::new(o.x, yy), Pos2::new(o.x + total.x, yy)], Stroke::new(1.0, LINE));
            }
            // kéo thả
            if let (Some((id, from_p, from_d)), Some((label, pc))) = (dragging, ghost) {
                let pos = ui.ctx().pointer_latest_pos().unwrap_or_default();
                let over = cells.iter().find(|(r, _, _)| r.contains(pos));
                if let Some((r, _, _)) = over {
                    p.rect_stroke(r.shrink(2.0), 4.0, Stroke::new(2.0, PRI), StrokeKind::Inside);
                }
                let lp = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("ghost")));
                let gr = Rect::from_min_size(pos - Vec2::new(20.0, 12.0), Vec2::new(cw - 8.0, 30.0));
                lp.rect_filled(gr, 5.0, c(pc));
                lp.with_clip_rect(gr).text(gr.min + Vec2::new(8.0, 7.0), Align2::LEFT_TOP, label, fp(13.0), Color32::WHITE);
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                if ui.input(|i| !i.pointer.any_down()) {
                    if let Some((_, pid, d)) = over {
                        let copy = ui.input(|i| i.modifiers.ctrl);
                        self.acts.push(Act::MoveTask { id, person: *pid, date: *d, copy: copy && !items.contains(&id), from_p, from_d });
                    }
                    self.drag = None;
                }
            }
        });
    }

    // ================= Lịch theo giờ =================
    fn cal_view(&mut self, ui: &mut egui::Ui) {
        const H0: u32 = 6;
        const H1: u32 = 22;
        const PX: f32 = 48.0;
        ui.horizontal(|ui| {
            self.week_nav(ui);
            let cur = if self.cal_person == 0 { "Tất cả nhân sự".to_string() } else { self.d.pname(self.cal_person) };
            egui::ComboBox::from_id_salt("calp").selected_text(cur).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.cal_person, 0, "Tất cả nhân sự");
                for p in &self.d.people {
                    ui.selectable_value(&mut self.cal_person, p.id, &p.name);
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(egui::RichText::new("+ Công việc").color(Color32::WHITE)).fill(PRI)).clicked() {
                    self.acts.push(Act::NewTask(self.cal_person, today(), Some(8 * 60)));
                }
                ui.label(egui::RichText::new("Bấm ô trống để tạo · kéo để dời · kéo mép dưới để đổi thời lượng").color(MUT));
            });
        });
        ui.add_space(6.0);
        let days: Vec<NaiveDate> = (0..7).map(|i| self.week + Duration::days(i)).collect();
        let td = today();
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            let lw = 56.0;
            let hh = 42.0;
            let cw = ((ui.available_width() - lw) / 7.0).max(130.0);
            let total = Vec2::new(lw + cw * 7.0, hh + (H1 - H0) as f32 * PX);
            let (rect, _) = ui.allocate_exact_size(total, Sense::hover());
            let p = ui.painter_at(rect);
            let o = rect.min;
            let top = o.y + hh;
            p.rect_filled(rect, 6.0, Color32::WHITE);
            for (i, d) in days.iter().enumerate() {
                let x = o.x + lw + cw * i as f32;
                let col = if *d == td { PRI } else { TXT };
                p.text(Pos2::new(x + cw / 2.0, o.y + 14.0), Align2::CENTER_CENTER, DOW[i], fb(14.0), col);
                p.text(Pos2::new(x + cw / 2.0, o.y + 30.0), Align2::CENTER_CENTER, dm(*d), fp(12.0), MUT);
                p.line_segment([Pos2::new(x, o.y), Pos2::new(x, o.y + total.y)], Stroke::new(1.0, LINE));
                if *d == td {
                    p.rect_filled(Rect::from_min_size(Pos2::new(x, top), Vec2::new(cw, total.y - hh)), 0.0, Color32::from_rgb(248, 251, 255));
                }
            }
            for h in 0..=(H1 - H0) {
                let y = top + h as f32 * PX;
                p.line_segment([Pos2::new(o.x + lw, y), Pos2::new(o.x + total.x, y)], Stroke::new(1.0, Color32::from_rgb(238, 240, 243)));
                if h > 0 {
                    p.text(Pos2::new(o.x + lw - 6.0, y), Align2::RIGHT_CENTER, format!("{:02}:00", H0 + h), fp(11.0), MUT);
                }
            }
            // ô trống: bấm để tạo
            let mut cols = vec![];
            for (i, d) in days.iter().enumerate() {
                let cr = Rect::from_min_size(Pos2::new(o.x + lw + cw * i as f32, top), Vec2::new(cw, total.y - hh));
                cols.push((cr, *d));
                let r = ui.interact(cr, Id::new(("calcol", *d)), Sense::click());
                if r.clicked() {
                    if let Some(pos) = r.interact_pointer_pos() {
                        let m = H0 * 60 + (((pos.y - top) / PX * 60.0) as u32 / 30) * 30;
                        self.acts.push(Act::NewTask(self.cal_person, *d, Some(m)));
                    }
                }
            }
            let y_of = |m: u32| top + (m as f32 - (H0 * 60) as f32) / 60.0 * PX;
            let (ents, _items) = self.entries(self.week, self.week + Duration::days(6));
            for (ci, d) in days.iter().enumerate() {
                let mut ts: Vec<&Task> = ents.iter().filter(|t| t.date == *d && t.start_min.is_some() && (self.cal_person == 0 || t.person == self.cal_person)).collect();
                ts.sort_by_key(|t| t.start_min);
                let mut lanes: Vec<u32> = vec![];
                let mut lane_of = vec![];
                for t in &ts {
                    let s = t.start_min.unwrap();
                    let e = s + (t.hours.max(0.5) * 60.0) as u32;
                    let l = lanes.iter().position(|x| *x <= s).unwrap_or_else(|| { lanes.push(0); lanes.len() - 1 });
                    lanes[l] = e;
                    lane_of.push(l);
                }
                let n = lanes.len().max(1) as f32;
                let x0 = o.x + lw + cw * ci as f32;
                for (t, l) in ts.iter().zip(lane_of) {
                    let s = t.start_min.unwrap();
                    let lw2 = (cw - 6.0) / n;
                    let mut r = Rect::from_min_size(Pos2::new(x0 + 3.0 + lw2 * l as f32, y_of(s)), Vec2::new(lw2 - 2.0, (t.hours.max(0.5) * PX - 2.0).max(18.0)));
                    if let Some(dr) = self.drag.as_ref().filter(|dr| dr.id == t.id && dr.from_d == t.date && dr.from_p == t.person) {
                        match dr.k {
                            DK::CalMove => r = r.translate(dr.off),
                            DK::CalResize => r.max.y = (r.max.y + dr.off.y).max(r.min.y + PX / 4.0),
                            _ => {}
                        }
                    }
                    let pc = self.d.person(t.person).map(|p| p.color).unwrap_or([136, 136, 136]);
                    let mut col = c(pc);
                    if t.status == Status::Done {
                        col = col.gamma_multiply(0.55);
                    }
                    let body = ui.interact(Rect::from_min_max(r.min, Pos2::new(r.max.x, r.max.y - 6.0)), Id::new(("ev", t.id, t.person, t.date)), Sense::click_and_drag());
                    let rz = ui.interact(Rect::from_min_max(Pos2::new(r.min.x, r.max.y - 6.0), r.max), Id::new(("evrz", t.id, t.person, t.date)), Sense::drag());
                    if rz.hovered() || rz.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                    } else if body.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                    }
                    for (resp, k) in [(&body, DK::CalMove), (&rz, DK::CalResize)] {
                        if resp.drag_started() {
                            self.drag = Some(Drag { k, id: t.id, off: Vec2::ZERO, from_p: t.person, from_d: t.date });
                        }
                        if resp.dragged() {
                            if let Some(dr) = self.drag.as_mut() {
                                dr.off += resp.drag_delta();
                            }
                        }
                        if resp.drag_stopped() {
                            if let Some(dr) = self.drag.take() {
                                if k == DK::CalResize {
                                    let h = ((r.height() + 2.0) / PX * 4.0).round() / 4.0;
                                    self.acts.push(Act::TaskHours { id: t.id, h: h.max(0.25) });
                                } else {
                                    let m = ((r.min.y - top) / PX * 60.0 / 15.0).round() as i32 * 15 + (H0 * 60) as i32;
                                    let m = m.clamp((H0 * 60) as i32, (H1 * 60 - 15) as i32) as u32;
                                    let pos = ui.ctx().pointer_latest_pos().unwrap_or(r.center());
                                    let day = cols.iter().find(|(cr, _)| pos.x >= cr.min.x && pos.x < cr.max.x).map(|(_, d)| *d).unwrap_or(*d);
                                    let _ = dr;
                                    self.acts.push(Act::TaskTime { id: t.id, date: day, start: m, from_d: t.date });
                                }
                            }
                        }
                    }
                    if body.clicked() {
                        self.acts.push(Act::EditTask(t.id));
                    }
                    let lp = if self.drag.as_ref().map(|d| (d.id, d.from_d, d.from_p)) == Some((t.id, t.date, t.person)) {
                        ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("evdrag")))
                    } else {
                        p.clone()
                    };
                    lp.rect_filled(r, 5.0, col);
                    let cp = lp.with_clip_rect(r.shrink(2.0));
                    let g = cp.layout(t.title.clone(), fb(12.5), Color32::WHITE, r.width() - 10.0);
                    let gh = g.size().y;
                    cp.galley(r.min + Vec2::new(5.0, 3.0), g, Color32::WHITE);
                    let mut sub = format!("{} · {}h", hm(s), t.hours);
                    if self.cal_person == 0 {
                        sub += &format!(" · {}", self.d.pname(t.person));
                    }
                    cp.text(r.min + Vec2::new(5.0, 4.0 + gh), Align2::LEFT_TOP, sub, fp(11.5), Color32::from_white_alpha(230));
                }
            }
            // vạch giờ hiện tại
            if let Some(i) = days.iter().position(|d| *d == td) {
                let now = chrono::Local::now();
                let m = now.hour() * 60 + now.minute();
                if m > H0 * 60 && m < H1 * 60 {
                    let x = o.x + lw + cw * i as f32;
                    let y = y_of(m);
                    p.line_segment([Pos2::new(x, y), Pos2::new(x + cw, y)], Stroke::new(2.0, Color32::from_rgb(234, 67, 53)));
                    p.circle_filled(Pos2::new(x, y), 4.0, Color32::from_rgb(234, 67, 53));
                }
            }
        });
        let (ents, _) = self.entries(self.week, self.week + Duration::days(6));
        let un = ents.iter().filter(|t| t.start_min.is_none() && t.date >= self.week && t.date <= self.week + Duration::days(6) && (self.cal_person == 0 || t.person == self.cal_person)).count();
        if un > 0 {
            ui.label(egui::RichText::new(format!("{un} công việc trong tuần chưa đặt giờ — xem ở tab Lịch tuần.")).color(MUT));
        }
    }

    // ================= Gantt =================
    fn gantt(&mut self, ui: &mut egui::Ui, key: &str, rows: Vec<GRow>) {
        const DW: f32 = 26.0;
        const RH: f32 = 32.0;
        const HH: f32 = 36.0;
        let td = today();
        let mut dates = vec![td];
        for r in &rows {
            if let GRow::Item { id, .. } = r {
                if let Some(i) = self.d.projects.iter().flat_map(|p| &p.sections).flat_map(|s| &s.items).find(|i| i.id == *id) {
                    if let Some(s) = i.start {
                        dates.push(s);
                        dates.push(i.end.unwrap_or(s));
                    }
                }
            }
        }
        let a = monday(*dates.iter().min().unwrap()) - Duration::days(7);
        let b = *dates.iter().max().unwrap() + Duration::days(21);
        let n = (b - a).num_days() as usize + 1;
        let lw = 280.0;
        let height = HH + rows.len() as f32 * RH;
        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                // cột tên
                let (lr, _) = ui.allocate_exact_size(Vec2::new(lw, height), Sense::hover());
                let p = ui.painter_at(lr);
                p.rect_filled(Rect::from_min_size(lr.min, Vec2::new(lw, HH)), 0.0, Color32::from_rgb(250, 251, 252));
                p.text(lr.min + Vec2::new(10.0, HH / 2.0), Align2::LEFT_CENTER, "Đầu việc", fb(13.5), TXT);
                for (k, r) in rows.iter().enumerate() {
                    let y = lr.min.y + HH + k as f32 * RH;
                    let rr = Rect::from_min_size(Pos2::new(lr.min.x, y), Vec2::new(lw, RH));
                    let cp = p.with_clip_rect(rr);
                    match r {
                        GRow::Group(t) => {
                            cp.rect_filled(rr, 0.0, Color32::from_rgb(250, 251, 252));
                            cp.text(rr.left_center() + Vec2::new(10.0, 0.0), Align2::LEFT_CENTER, t, fb(13.5), TXT);
                        }
                        GRow::Item { label, color, sub, .. } => {
                            cp.circle_filled(rr.left_center() + Vec2::new(14.0, 0.0), 4.5, c(*color));
                            let sw = cp.text(rr.right_center() - Vec2::new(8.0, 0.0), Align2::RIGHT_CENTER, sub, fp(11.0), MUT);
                            cp.with_clip_rect(Rect::from_min_max(rr.min, Pos2::new(sw.min.x - 4.0, rr.max.y)))
                                .text(rr.left_center() + Vec2::new(24.0, 0.0), Align2::LEFT_CENTER, label, fp(13.0), TXT);
                        }
                    }
                    p.line_segment([rr.left_bottom(), rr.right_bottom()], Stroke::new(1.0, Color32::from_rgb(240, 241, 243)));
                }
                p.line_segment([lr.right_top(), lr.right_bottom()], Stroke::new(1.0, LINE));
                // vùng thời gian
                let mut sa = egui::ScrollArea::horizontal().id_salt(("gantt", key.to_string())).auto_shrink([false, true]);
                if self.gantt_init.insert(key.to_string()) {
                    sa = sa.horizontal_scroll_offset(((td - a).num_days() as f32 * DW - 250.0).max(0.0));
                }
                sa.show(ui, |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(n as f32 * DW, height), Sense::hover());
                    let p = ui.painter_at(rect);
                    let o = rect.min;
                    p.rect_filled(Rect::from_min_size(o, Vec2::new(rect.width(), HH)), 0.0, Color32::from_rgb(250, 251, 252));
                    for k in 0..n {
                        let d = a + Duration::days(k as i64);
                        let x = o.x + k as f32 * DW;
                        let col = Rect::from_min_size(Pos2::new(x, o.y), Vec2::new(DW, height));
                        if d == td {
                            p.rect_filled(col, 0.0, Color32::from_rgb(253, 231, 231));
                        } else if d.weekday().num_days_from_monday() >= 5 {
                            p.rect_filled(col, 0.0, Color32::from_rgb(247, 247, 249));
                        }
                        if d.day() == 1 || (k == 0 && d.day() < 25) {
                            p.text(Pos2::new(x + 2.0, o.y + 4.0), Align2::LEFT_TOP, format!("T{}/{}", d.month(), d.year() % 100), fb(10.5), TXT);
                        }
                        p.text(Pos2::new(x + DW / 2.0, o.y + 26.0), Align2::CENTER_CENTER, d.day().to_string(), fp(10.5), MUT);
                        p.line_segment([Pos2::new(x, o.y + 18.0), Pos2::new(x, o.y + height)], Stroke::new(1.0, Color32::from_rgb(242, 243, 245)));
                    }
                    let tx = o.x + (td - a).num_days() as f32 * DW + DW / 2.0;
                    p.line_segment([Pos2::new(tx, o.y + HH), Pos2::new(tx, o.y + height)], Stroke::new(1.5, Color32::from_rgba_unmultiplied(234, 67, 53, 140)));
                    for (k, r) in rows.iter().enumerate() {
                        let y = o.y + HH + k as f32 * RH;
                        p.line_segment([Pos2::new(o.x, y + RH), Pos2::new(rect.max.x, y + RH)], Stroke::new(1.0, Color32::from_rgb(240, 241, 243)));
                        let GRow::Item { id, color, .. } = r else { continue };
                        let Some(it) = self.d.projects.iter().flat_map(|p| &p.sections).flat_map(|s| &s.items).find(|i| i.id == *id) else { continue };
                        let Some(s) = it.start else { continue };
                        let e = it.end.unwrap_or(s);
                        let mut br = Rect::from_min_size(Pos2::new(o.x + (s - a).num_days() as f32 * DW + 1.0, y + 6.0), Vec2::new(((e - s).num_days() + 1) as f32 * DW - 2.0, RH - 12.0));
                        if let Some(dr) = self.drag.as_ref().filter(|d| d.id == *id) {
                            match dr.k {
                                DK::GMove => br = br.translate(Vec2::new(dr.off.x, 0.0)),
                                DK::GResize => br.max.x = (br.max.x + dr.off.x).max(br.min.x + DW - 2.0),
                                _ => {}
                            }
                        }
                        let body = ui.interact(Rect::from_min_max(br.min, Pos2::new(br.max.x - 7.0, br.max.y)), Id::new(("gb", *id, key.to_string())), Sense::click_and_drag());
                        let rz = ui.interact(Rect::from_min_max(Pos2::new(br.max.x - 7.0, br.min.y), br.max), Id::new(("gr", *id, key.to_string())), Sense::drag());
                        if rz.hovered() || rz.dragged() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                        } else if body.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                        }
                        for (resp, kk) in [(&body, DK::GMove), (&rz, DK::GResize)] {
                            if resp.drag_started() {
                                self.drag = Some(Drag { k: kk, id: *id, off: Vec2::ZERO, from_p: 0, from_d: td });
                            }
                            if resp.dragged() {
                                if let Some(dr) = self.drag.as_mut() {
                                    dr.off += resp.drag_delta();
                                }
                            }
                            if resp.drag_stopped() {
                                if let Some(dr) = self.drag.take() {
                                    let dd = (dr.off.x / DW).round() as i64;
                                    if dd != 0 {
                                        if kk == DK::GMove {
                                            self.acts.push(Act::ShiftItem { id: *id, ds: dd, de: dd });
                                        } else {
                                            self.acts.push(Act::ShiftItem { id: *id, ds: 0, de: dd });
                                        }
                                    }
                                }
                            }
                        }
                        if body.clicked() {
                            self.acts.push(Act::EditItem(*id));
                        }
                        let pct = it.pct();
                        p.rect_filled(br, 4.0, c(*color));
                        p.rect_filled(Rect::from_min_size(br.min, Vec2::new(br.width() * pct / 100.0, br.height())), 4.0, Color32::from_black_alpha(55));
                        p.with_clip_rect(br.shrink(1.0)).text(br.left_center() + Vec2::new(6.0, 0.0), Align2::LEFT_CENTER, format!("{:.0}% · {}", pct, it.title), fp(11.5), Color32::WHITE);
                        if it.status != Status::Done && e < td {
                            p.text(br.right_center() + Vec2::new(4.0, 0.0), Align2::LEFT_CENTER, "trễ hạn", fp(11.0), Color32::from_rgb(217, 48, 37));
                        }
                        body.on_hover_text(format!("{}\n{} → {}\n{} · {:.0}%", it.title, dmo(it.start), dmo(it.end), it.status.vn(), pct));
                    }
                });
            });
        });
        if !rows.iter().any(|r| matches!(r, GRow::Item { .. })) {
            ui.label(egui::RichText::new("Chưa có đầu việc nào có ngày.").color(MUT));
        }
    }

    // ================= Tổng quan =================
    fn overview(&mut self, ui: &mut egui::Ui) {
        let td = today();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Tổng quan các dự án");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(egui::RichText::new("+ Dự án mới").color(Color32::WHITE)).fill(PRI)).clicked() {
                        self.open(Edit::Project { p: Project { color: PALETTE[self.d.projects.len() % 10], name: "Dự án mới".into(), ..Default::default() }, new: true });
                    }
                });
            });
            ui.add_space(6.0);
            let per_row = (((ui.available_width() + 8.0) / (330.0 + 24.0 + 8.0)).floor() as usize).max(1);
            for chunk in self.d.projects.chunks(per_row) {
            ui.horizontal_top(|ui| {
                for p in chunk {
                    card(ui, 330.0, |ui| {
                        ui.horizontal(|ui| {
                            dot(ui, p.color);
                            if ui.link(egui::RichText::new(&p.name).font(fb(15.0))).clicked() {
                                self.acts.push(Act::GoProject(p.id));
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(format!("{:.0}%", p.progress())).font(fb(15.0)));
                            });
                        });
                        ui.add(egui::ProgressBar::new(p.progress() / 100.0).desired_height(8.0).fill(c(p.color)));
                        if !p.progress_note.is_empty() {
                            ui.add(egui::Label::new(egui::RichText::new(format!("Tiến độ: {}{}", p.progress_note,
                                p.progress_date.map(|d| format!(" ({})", dm(d))).unwrap_or_default())).color(PRI)).wrap_mode(egui::TextWrapMode::Wrap));
                        }
                        for s in &p.sections {
                            let d = s.items.iter().filter(|i| i.status == Status::Done).count();
                            ui.horizontal(|ui| {
                                ui.label(&s.title);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new(format!("{d}/{} xong", s.items.len())).color(MUT));
                                });
                            });
                        }
                    });
                }
            });
            ui.add_space(4.0);
            }
            ui.add_space(6.0);
            ui.horizontal_top(|ui| {
                let late: Vec<(u64, String, String, NaiveDate)> = self.d.projects.iter().flat_map(|p| p.sections.iter().flat_map(move |s| s.items.iter().map(move |i| (p, i))))
                    .filter(|(_, i)| i.end.map(|e| e < td).unwrap_or(false) && i.status != Status::Done)
                    .map(|(p, i)| (i.id, i.title.clone(), p.name.clone(), i.end.unwrap())).collect();
                card(ui, 400.0, |ui| {
                    ui.label(egui::RichText::new(format!("Đầu việc trễ hạn ({})", late.len())).font(fb(15.0)));
                    if late.is_empty() { ui.label(egui::RichText::new("Không có").color(MUT)); }
                    for (id, t, p, e) in &late {
                        ui.horizontal(|ui| {
                            if ui.link(t).clicked() { self.acts.push(Act::EditItem(*id)); }
                            ui.label(egui::RichText::new(format!("{p} · hạn {}", dm(*e))).color(MUT));
                        });
                    }
                });
                let todays: Vec<(u64, String, String)> = self.d.tasks.iter().filter(|t| t.date == td)
                    .map(|t| (t.id, t.title.clone(), format!("{} {}", self.d.pname(t.person), t.start_min.map(hm).unwrap_or_default()))).collect();
                card(ui, 400.0, |ui| {
                    ui.label(egui::RichText::new(format!("Hôm nay ({})", todays.len())).font(fb(15.0)));
                    if todays.is_empty() { ui.label(egui::RichText::new("Không có").color(MUT)); }
                    for (id, t, s) in &todays {
                        ui.horizontal(|ui| {
                            if ui.link(t).clicked() { self.acts.push(Act::EditTask(*id)); }
                            ui.label(egui::RichText::new(s).color(MUT));
                        });
                    }
                });
            });
            ui.add_space(10.0);
            ui.label(egui::RichText::new("Tiến độ tổng thể").font(fb(17.0)));
            let mut rows = vec![];
            for p in &self.d.projects {
                rows.push(GRow::Group(p.name.clone()));
                for s in p.sections.iter().filter(|s| s.kind == Kind::List) {
                    for i in &s.items {
                        rows.push(GRow::Item { id: i.id, label: format!("{} › {}", s.title, i.title), color: p.color, sub: self.d.names(&i.assignees) });
                    }
                }
            }
            self.gantt(ui, "all", rows);
        });
    }

    // ================= Dự án =================
    fn projects(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let Some(p) = self.d.project(self.cur_proj).cloned() else {
            ui.label("Chưa có dự án. Bấm \"+ Dự án mới\" ở cột bên trái.");
            return;
        };
        ui.horizontal(|ui| {
            dot(ui, p.color);
            ui.heading(&p.name);
            ui.label(egui::RichText::new(&p.client).color(MUT));
            ui.add_space(8.0);
            // ô ghi tiến độ dự án: sửa vào bản nháp, rời ô thì lưu
            let key = Id::new(("pnote", p.id));
            let mut buf: String = ui.ctx().data(|d| d.get_temp(key)).unwrap_or_else(|| p.progress_note.clone());
            let r = ui.add(egui::TextEdit::multiline(&mut buf).desired_rows(1).desired_width(560.0)
                .hint_text("Tiến độ dự án: vd. Đã duyệt shop, chờ vật tư, dự kiến lắp đặt 20/12…"));
            if r.has_focus() {
                ui.ctx().data_mut(|d| d.insert_temp(key, buf.clone()));
            } else {
                ui.ctx().data_mut(|d| d.remove::<String>(key));
                if r.lost_focus() && buf != p.progress_note {
                    if let Some(x) = self.d.projects.iter_mut().find(|x| x.id == p.id) {
                        x.progress_note = buf.trim().to_string();
                        x.progress_date = Some(today());
                        self.dirty = true;
                    }
                }
            }
            if let Some(dt) = p.progress_date {
                ui.label(egui::RichText::new(format!("cập nhật {}", dm(dt))).color(MUT).size(12.0));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("+ Hạng mục").clicked() {
                    self.open(Edit::Section { s: Section { title: String::new(), ..Default::default() }, new: true });
                }
                if ui.button("Sửa dự án").clicked() {
                    self.open(Edit::Project { p: p.clone(), new: false });
                }
            });
        });
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(self.cur_sec == OV, egui::RichText::new("Tổng quan").size(15.0).strong()).clicked() {
                self.cur_sec = OV;
            }
            if ui.selectable_label(self.cur_sec == SITE, egui::RichText::new(format!("Nhật ký hiện trường ({})", p.reports.len())).size(15.0)).clicked() {
                self.cur_sec = SITE;
            }
            for s in &p.sections {
                let lbl = format!("{} ({})", s.title, s.items.len());
                let r = ui.selectable_label(self.cur_sec == s.id, egui::RichText::new(lbl).size(15.0));
                if r.clicked() {
                    self.cur_sec = s.id;
                }
                if let Some(did) = self.item_drag() {
                    if self.item_loc(did).map(|(_, k)| k) == Some(s.kind) && s.id != self.cur_sec {
                        self.drops.push((r.rect, DropT::Sec(s.id)));
                        let hov = ui.ctx().pointer_latest_pos().map(|p| r.rect.contains(p)).unwrap_or(false);
                        ui.painter().rect_stroke(r.rect.expand(2.0), 6.0, Stroke::new(if hov { 2.5 } else { 1.0 }, PRI), StrokeKind::Outside);
                    }
                }
            }
            if ui.selectable_label(self.cur_sec == 0, egui::RichText::new("Tiến độ (Gantt)").size(15.0)).clicked() {
                self.cur_sec = 0;
            }
        });
        ui.separator();
        if self.cur_sec == OV {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.project_overview(ui, &p));
            return;
        }
        if self.cur_sec == SITE {
            self.site_view(ui, &p);
            return;
        }
        if self.cur_sec == 0 {
            let mut rows = vec![];
            for s in p.sections.iter().filter(|s| s.kind == Kind::List) {
                rows.push(GRow::Group(s.title.clone()));
                for i in &s.items {
                    let pc = i.assignees.first().and_then(|a| self.d.person(*a)).map(|x| x.color).unwrap_or(p.color);
                    rows.push(GRow::Item { id: i.id, label: i.title.clone(), color: pc, sub: self.d.names(&i.assignees) });
                }
            }
            ui.label(egui::RichText::new("Kéo thanh để dời ngày · kéo mép phải để kéo dài / rút ngắn · bấm để sửa").color(MUT));
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.gantt(ui, &format!("p{}", p.id), rows));
            return;
        }
        let Some(s) = p.sections.iter().find(|s| s.id == self.cur_sec).cloned() else { return };
        ui.horizontal(|ui| {
            let what = if s.kind == Kind::Swatch { "+ Thêm mẫu" } else { "+ Thêm đầu việc" };
            if ui.add(egui::Button::new(egui::RichText::new(what).color(Color32::WHITE)).fill(PRI)).clicked() {
                self.new_item(&s);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Sửa / xóa hạng mục").clicked() {
                    self.open(Edit::Section { s: s.clone(), new: false });
                }
                if ui.button("Sang phải ›").on_hover_text("Chuyển hạng mục sang phải").clicked() {
                    self.move_sec(1);
                }
                if ui.button("‹ Sang trái").on_hover_text("Chuyển hạng mục sang trái").clicked() {
                    self.move_sec(-1);
                }
            });
        });
        ui.add_space(4.0);
        if s.kind == Kind::List {
            self.section_files(ui, &p, &s);
            ui.add_space(6.0);
        }
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            if s.kind == Kind::Swatch {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
                    for i in &s.items {
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(180.0, 200.0), Sense::click_and_drag());
                        if resp.drag_started() {
                            self.drag = Some(Drag { k: DK::Item, id: i.id, off: Vec2::ZERO, from_p: 0, from_d: today() });
                        }
                        if self.item_drag().is_some_and(|d| d != i.id) {
                            self.drops.push((r, DropT::Before(i.id)));
                            if ui.ctx().pointer_latest_pos().is_some_and(|p| r.contains(p)) {
                                ui.painter().line_segment([r.left_top() - Vec2::new(6.0, 0.0), r.left_bottom() - Vec2::new(6.0, 0.0)], Stroke::new(3.0, PRI));
                            }
                        }
                        let p = ui.painter_at(r);
                        p.rect_filled(r, 8.0, Color32::WHITE);
                        let top = Rect::from_min_size(r.min, Vec2::new(r.width(), 115.0));
                        p.rect_filled(top, CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 }, c(i.color.unwrap_or([238, 238, 238])));
                        if let Some(t) = self.texture(ctx, &i.img) {
                            let sz = t.resolution_vec2();
                            let k = (top.width() / sz.x).max(top.height() / sz.y);
                            let uvw = top.width() / (sz.x * k);
                            let uvh = top.height() / (sz.y * k);
                            let uv = Rect::from_min_max(Pos2::new((1.0 - uvw) / 2.0, (1.0 - uvh) / 2.0), Pos2::new((1.0 + uvw) / 2.0, (1.0 + uvh) / 2.0));
                            p.image(t.id(), top, uv, Color32::WHITE);
                            if let Some(col) = i.color {
                                p.rect_filled(Rect::from_min_size(top.min + Vec2::new(6.0, 6.0), Vec2::new(34.0, 22.0)), 3.0, c(col));
                            }
                        }
                        pill(&p, top.right_bottom() - Vec2::new(6.0, 6.0), i.status);
                        let cp = p.with_clip_rect(r.shrink(4.0));
                        let mut y = top.max.y + 8.0;
                        cp.text(Pos2::new(r.min.x + 10.0, y), Align2::LEFT_TOP, &i.title, fb(14.0), TXT);
                        y += 20.0;
                        let hex = i.color.map(|c| format!(" · #{:02x}{:02x}{:02x}", c[0], c[1], c[2])).unwrap_or_default();
                        cp.text(Pos2::new(r.min.x + 10.0, y), Align2::LEFT_TOP, format!("{}{}", i.code, hex), fp(12.5), MUT);
                        y += 18.0;
                        if !i.location.is_empty() {
                            cp.text(Pos2::new(r.min.x + 10.0, y), Align2::LEFT_TOP, format!("Vị trí: {}", i.location), fp(12.0), TXT);
                            y += 16.0;
                        }
                        for f in &i.fields {
                            cp.text(Pos2::new(r.min.x + 10.0, y), Align2::LEFT_TOP, format!("{}: {}", f.k, f.v), fp(12.0), TXT);
                            y += 16.0;
                        }
                        let st = if resp.hovered() { Stroke::new(1.5, PRI) } else { Stroke::new(1.0, LINE) };
                        p.rect_stroke(r, 8.0, st, StrokeKind::Inside);
                        if resp.clicked() {
                            self.acts.push(Act::EditItem(i.id));
                        }
                    }
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(180.0, 200.0), Sense::click());
                    ui.painter().rect_stroke(r, 8.0, Stroke::new(2.0, if resp.hovered() { PRI } else { LINE }), StrokeKind::Inside);
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, "+", fp(36.0), MUT);
                    if resp.clicked() {
                        self.new_item(&s);
                    }
                });
            } else {
                let keys: Vec<String> = {
                    let mut k: Vec<String> = vec![];
                    for i in &s.items {
                        for f in &i.fields {
                            if !f.k.is_empty() && !k.contains(&f.k) {
                                k.push(f.k.clone());
                            }
                        }
                    }
                    k
                };
                egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).inner_margin(8.0).show(ui, |ui| {
                    egui::Grid::new(("list", s.id)).striped(true).min_col_width(40.0).spacing([16.0, 8.0]).show(ui, |ui| {
                        for h in ["#", "Đầu việc", "Phụ trách", "Bắt đầu", "Kết thúc", "Trạng thái", "Tiến độ"] {
                            ui.label(egui::RichText::new(h).font(fb(13.5)));
                        }
                        for k in &keys {
                            ui.label(egui::RichText::new(k).font(fb(13.5)));
                        }
                        ui.label(egui::RichText::new("Kết quả").font(fb(13.5)));
                        ui.label(egui::RichText::new("Ghi chú").font(fb(13.5)));
                        ui.end_row();
                        let td = today();
                        for (n, i) in s.items.iter().enumerate() {
                            ui.label((n + 1).to_string());
                            let tr = ui.add(egui::Label::new(egui::RichText::new(&i.title).strong().color(if self.item_drag() == Some(i.id) { MUT } else { TXT })).sense(Sense::click_and_drag()))
                                .on_hover_cursor(egui::CursorIcon::Grab).on_hover_text("Bấm để sửa · kéo thả sang tab hạng mục khác, sang dự án khác (cột trái) hoặc lên dòng khác để đổi thứ tự");
                            if tr.clicked() {
                                self.acts.push(Act::EditItem(i.id));
                            }
                            if tr.drag_started() {
                                self.drag = Some(Drag { k: DK::Item, id: i.id, off: Vec2::ZERO, from_p: 0, from_d: today() });
                            }
                            if self.item_drag().is_some_and(|d| d != i.id) {
                                let rr = Rect::from_min_max(Pos2::new(ui.min_rect().min.x, tr.rect.min.y - 4.0), Pos2::new(ui.min_rect().max.x.max(tr.rect.max.x + 600.0), tr.rect.max.y + 4.0));
                                self.drops.push((rr, DropT::Before(i.id)));
                                if ui.ctx().pointer_latest_pos().is_some_and(|p| rr.contains(p)) {
                                    ui.painter().line_segment([Pos2::new(rr.min.x, rr.min.y), Pos2::new(rr.min.x + 900.0, rr.min.y)], Stroke::new(2.5, PRI));
                                }
                            }
                            ui.horizontal(|ui| {
                                let ps: Vec<&Person> = i.assignees.iter().filter_map(|a| self.d.person(*a)).collect();
                                if !ps.is_empty() {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    let n = ps.len();
                                    for (k, pp) in ps.into_iter().enumerate() {
                                        dot(ui, pp.color);
                                        ui.label(if k + 1 < n { format!("{},", pp.name) } else { pp.name.clone() });
                                        ui.add_space(4.0);
                                    }
                                } else {
                                    ui.label(egui::RichText::new("—").color(MUT));
                                }
                            });
                            ui.label(dmo(i.start));
                            ui.horizontal(|ui| {
                                ui.label(dmo(i.end));
                                if i.end.map(|e| e < td).unwrap_or(false) && i.status != Status::Done {
                                    ui.label(egui::RichText::new("trễ hạn").color(Color32::from_rgb(217, 48, 37)));
                                }
                            });
                            ui.label(egui::RichText::new(i.status.vn()).color(c(i.status.color())).strong());
                            ui.add(egui::ProgressBar::new(i.pct() / 100.0).desired_width(110.0).text(format!("{:.0}%", i.pct())));
                            for k in &keys {
                                ui.label(i.fields.iter().find(|f| &f.k == k).map(|f| f.v.clone()).unwrap_or_default());
                            }
                            {
                                let mut parts = vec![];
                                if !i.result.trim().is_empty() { parts.push("có nội dung".to_string()); }
                                if !i.result_imgs.is_empty() { parts.push(format!("{} ảnh", i.result_imgs.len())); }
                                if !i.result_files.is_empty() { parts.push(format!("{} file", i.result_files.len())); }
                                let tip = if i.result.trim().is_empty() { "Bấm tên đầu việc để cập nhật kết quả".to_string() } else { i.result.clone() };
                                ui.label(egui::RichText::new(if parts.is_empty() { "—".into() } else { parts.join(", ") }).color(if parts.is_empty() { MUT } else { c(Status::Done.color()) })).on_hover_text(tip);
                            }
                            ui.label(&i.note);
                            ui.end_row();
                        }
                    });
                    if s.items.is_empty() {
                        ui.label(egui::RichText::new("Chưa có đầu việc").color(MUT));
                    }
                });
            }
        });
    }
    fn project_overview(&mut self, ui: &mut egui::Ui, p: &Project) {
        let td = today();
        let red = Color32::from_rgb(217, 48, 37);
        let all: Vec<(&Section, &Item)> = p.sections.iter().flat_map(|s| s.items.iter().map(move |i| (s, i))).collect();
        let late = |i: &Item| i.end.is_some_and(|e| e < td) && i.status != Status::Done;
        // dòng tóm tắt
        ui.horizontal(|ui| {
            let total = all.len();
            let done = all.iter().filter(|(_, i)| i.status == Status::Done).count();
            let nlate = all.iter().filter(|(_, i)| late(i)).count();
            for (lbl, v, col) in [("Tổng đầu việc", total.to_string(), TXT), ("Hoàn thành", done.to_string(), c(Status::Done.color())),
                ("Đang làm", all.iter().filter(|(_, i)| i.status == Status::Doing).count().to_string(), c(Status::Doing.color())),
                ("Trễ hạn", nlate.to_string(), if nlate > 0 { red } else { MUT }), ("Tiến độ chung", format!("{:.0}%", p.progress()), PRI)] {
                card(ui, 150.0, |ui| {
                    ui.label(egui::RichText::new(lbl).color(MUT));
                    ui.label(egui::RichText::new(v).font(fb(24.0)).color(col));
                });
            }
        });
        ui.add_space(8.0);
        ui.label(egui::RichText::new("Theo từng khâu").font(fb(16.0)));
        let per_row = (((ui.available_width() + 12.0) / (300.0 + 24.0 + 12.0)).floor() as usize).max(1);
        for chunk in p.sections.chunks(per_row) {
        ui.horizontal_top(|ui| {
            for s in chunk {
                let resp = egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.vertical(|ui| {
                        let n = s.items.len();
                        let done = s.items.iter().filter(|i| i.status == Status::Done).count();
                        let pct = if s.kind == Kind::Swatch {
                            if n == 0 { 0.0 } else { done as f32 * 100.0 / n as f32 }
                        } else if n == 0 { 0.0 } else { s.items.iter().map(|i| i.pct()).sum::<f32>() / n as f32 };
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&s.title).font(fb(15.0)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(format!("{pct:.0}%")).font(fb(15.0)));
                            });
                        });
                        ui.add(egui::ProgressBar::new(pct / 100.0).desired_height(8.0).fill(c(p.color)));
                        if n == 0 {
                            ui.label(egui::RichText::new("Chưa có đầu việc").color(MUT));
                            return;
                        }
                        ui.horizontal_wrapped(|ui| {
                            for st in Status::ALL {
                                let k = s.items.iter().filter(|i| i.status == st).count();
                                if k > 0 {
                                    ui.label(egui::RichText::new(format!("{} {}", st.vn(), k)).color(c(st.color())));
                                }
                            }
                        });
                        let nl = s.items.iter().filter(|i| late(i)).count();
                        if nl > 0 {
                            ui.label(egui::RichText::new(format!("{nl} việc trễ hạn")).color(red).strong());
                        }
                        let mut ppl: Vec<String> = s.items.iter().flat_map(|i| i.assignees.iter()).map(|a| self.d.pname(*a)).filter(|n| !n.is_empty()).collect();
                        ppl.sort();
                        ppl.dedup();
                        if !ppl.is_empty() {
                            ui.label(egui::RichText::new(format!("Phụ trách: {}", ppl.join(", "))).color(MUT));
                        }
                        if let Some(i) = s.items.iter().filter(|i| i.status != Status::Done && i.end.is_some()).min_by_key(|i| i.end) {
                            ui.label(egui::RichText::new(format!("Hạn gần nhất: {} — {}", dmo(i.end), i.title)).color(if late(i) { red } else { TXT }));
                        }
                    });
                }).response.interact(Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Bấm để mở khâu này");
                if resp.clicked() {
                    self.cur_sec = s.id;
                }
                if let Some(did) = self.item_drag() {
                    if self.item_loc(did).map(|(_, k)| k) == Some(s.kind) {
                        self.drops.push((resp.rect, DropT::Sec(s.id)));
                    }
                }
            }
        });
        ui.add_space(4.0);
        }
        // việc cần chú ý
        let mut focus: Vec<&(&Section, &Item)> = all.iter().filter(|(s, i)| s.kind == Kind::List && i.status != Status::Done).collect();
        focus.sort_by_key(|(_, i)| (!late(i), i.end.unwrap_or(NaiveDate::MAX)));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(format!("Việc chưa hoàn thành ({})", focus.len())).font(fb(16.0)));
            ui.add_space(10.0);
            if ui.add(egui::Button::new(egui::RichText::new("+ Thêm nhanh nhiệm vụ").color(Color32::WHITE)).fill(PRI)).clicked() {
                self.quick_add(p);
            }
        });
        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).inner_margin(8.0).show(ui, |ui| {
            egui::Grid::new(("pov", p.id)).striped(true).spacing([18.0, 8.0]).show(ui, |ui| {
                for h in ["Xong", "Khâu", "Đầu việc", "Phụ trách", "Kết thúc", "Trạng thái", "Tiến độ", "Ghi chú"] {
                    ui.label(egui::RichText::new(h).font(fb(13.5)));
                }
                ui.end_row();
                for (s, i) in focus {
                    let mut done = false;
                    if ui.checkbox(&mut done, "").on_hover_text("Tích để đánh dấu hoàn thành").changed() && done {
                        self.acts.push(Act::DoneItem(i.id));
                    }
                    ui.label(egui::RichText::new(&s.title).color(MUT));
                    if ui.link(&i.title).clicked() {
                        self.acts.push(Act::EditItem(i.id));
                    }
                    ui.label(self.d.names(&i.assignees));
                    ui.label(egui::RichText::new(format!("{}{}", dmo(i.end), if late(i) { "  (trễ)" } else { "" })).color(if late(i) { red } else { TXT }));
                    ui.label(egui::RichText::new(i.status.vn()).color(c(i.status.color())));
                    ui.add(egui::ProgressBar::new(i.pct() / 100.0).desired_width(100.0).text(format!("{:.0}%", i.pct())));
                    ui.scope(|ui| {
                        ui.set_min_width(240.0);
                        ui.set_max_width(ui.available_width().clamp(240.0, 460.0));
                        ui.add(egui::Label::new(egui::RichText::new(&i.note).color(MUT)).wrap_mode(egui::TextWrapMode::Wrap));
                    });
                    ui.end_row();
                }
            });
        });
    }
    /// Khu "Bản vẽ / file hoàn thiện" của một hạng mục
    fn section_files(&mut self, ui: &mut egui::Ui, p: &Project, s: &Section) {
        let dir = result_dir(&p.name).join(safe_name(&s.title));
        let mut add: Vec<std::path::PathBuf> = vec![];
        if self.edit.is_none() {
            add.extend(ui.ctx().input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect::<Vec<_>>()));
        }
        let mut rm = None;
        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).inner_margin(10.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("Bản vẽ / file hoàn thiện ({})", s.files.len())).font(fb(14.5)));
                if ui.button("Tải file lên…").clicked() {
                    if let Some(fs) = rfd::FileDialog::new().pick_files() { add.extend(fs); }
                }
                if ui.button("Mở thư mục").on_hover_text(dir.display().to_string()).clicked() {
                    let _ = std::fs::create_dir_all(&dir);
                    open_path(&dir);
                }
                ui.label(egui::RichText::new("hoặc kéo thả file từ Explorer vào cửa sổ").color(MUT).size(12.5));
            });
            if !s.files.is_empty() {
                ui.add_space(4.0);
                egui::Grid::new(("secf", s.id)).spacing([16.0, 4.0]).show(ui, |ui| {
                    for (k, n) in s.files.iter().enumerate() {
                        let path = dir.join(n);
                        let meta = std::fs::metadata(&path).ok();
                        if ui.link(egui::RichText::new(n).color(if meta.is_some() { PRI } else { MUT })).on_hover_text("Bấm để mở file").clicked() && meta.is_some() {
                            open_path(&path);
                        }
                        match &meta {
                            Some(m) => {
                                let kb = m.len() as f64 / 1024.0;
                                ui.label(egui::RichText::new(if kb > 1024.0 { format!("{:.1} MB", kb / 1024.0) } else { format!("{kb:.0} KB") }).color(MUT));
                                let when = m.modified().ok().map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%d/%m/%Y %H:%M").to_string()).unwrap_or_default();
                                ui.label(egui::RichText::new(when).color(MUT));
                            }
                            None => { ui.label(egui::RichText::new("không tìm thấy file").color(Color32::from_rgb(217, 48, 37))); ui.label(""); }
                        }
                        if ui.small_button("x").on_hover_text("Bỏ khỏi danh sách (file vẫn còn trong thư mục)").clicked() { rm = Some(k); }
                        ui.end_row();
                    }
                });
            }
        });
        if add.is_empty() && rm.is_none() { return; }
        if let Some(sec) = self.d.projects.iter_mut().flat_map(|p| p.sections.iter_mut()).find(|x| x.id == s.id) {
            for f in add {
                if let Some(n) = copy_into(&dir, &f) {
                    if !sec.files.contains(&n) { sec.files.push(n); }
                }
            }
            if let Some(k) = rm { if k < sec.files.len() { sec.files.remove(k); } }
            self.dirty = true;
        }
    }
    /// Dải ảnh: dán Ctrl+V, chọn ảnh, kéo thả; lưu vào dir
    fn image_strip(&mut self, ui: &mut egui::Ui, imgs: &mut Vec<String>, dir: &std::path::Path, pasted: Vec<std::sync::Arc<egui::ColorImage>>, dropped: Vec<std::path::PathBuf>, title: &str) {
        let ctx = ui.ctx().clone();
        let save_img = |img: &egui::ColorImage| -> Option<String> {
            let _ = std::fs::create_dir_all(dir);
            let [w, h] = img.size();
            let raw: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
            let buf = image::RgbaImage::from_raw(w as u32, h as u32, raw)?;
            let name = format!("anh_{}.png", chrono::Local::now().format("%Y%m%d_%H%M%S%3f"));
            buf.save(dir.join(&name)).ok()?;
            Some(name)
        };
        for im in pasted { if let Some(n) = save_img(&im) { imgs.push(n); } }
        for f in dropped { if let Some(n) = copy_into(dir, &f) { imgs.push(n); } }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(format!("{title} ({})", imgs.len())).color(MUT));
            if ui.button("Dán ảnh (Ctrl+V)").clicked() {
                match arboard::Clipboard::new().and_then(|mut c| c.get_image()) {
                    Ok(im) => {
                        let ci = egui::ColorImage::from_rgba_unmultiplied([im.width, im.height], &im.bytes);
                        if let Some(n) = save_img(&ci) { imgs.push(n); }
                    }
                    Err(_) => self.msg = Some(("Bộ nhớ tạm không có ảnh".into(), self.now + 3.0)),
                }
            }
            if ui.button("Chọn ảnh…").clicked() {
                if let Some(fs) = rfd::FileDialog::new().add_filter("Ảnh", &["png", "jpg", "jpeg", "bmp", "gif", "webp"]).pick_files() {
                    for f in fs { if let Some(n) = copy_into(dir, &f) { imgs.push(n); } }
                }
            }
            if ui.button("Mở thư mục").clicked() { let _ = std::fs::create_dir_all(dir); open_path(dir); }
        });
        let mut rm = None;
        ui.horizontal_wrapped(|ui| {
            for (k, n) in imgs.iter().enumerate() {
                let path = dir.join(n);
                let (r, resp) = ui.allocate_exact_size(Vec2::new(120.0, 90.0), Sense::click());
                let p = ui.painter_at(r);
                p.rect_filled(r, 6.0, Color32::from_rgb(240, 242, 245));
                if let Some(t) = self.texture_at(&ctx, &path) {
                    let sz = t.size_vec2();
                    let k2 = (r.width() / sz.x).min(r.height() / sz.y);
                    p.image(t.id(), Rect::from_center_size(r.center(), sz * k2), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                p.rect_stroke(r, 6.0, Stroke::new(1.0, if resp.hovered() { PRI } else { LINE }), StrokeKind::Inside);
                let xr = Rect::from_min_size(Pos2::new(r.max.x - 22.0, r.min.y + 2.0), Vec2::splat(20.0));
                let xresp = ui.interact(xr, Id::new(("rmi", title, k)), Sense::click());
                p.rect_filled(xr, 10.0, Color32::from_black_alpha(140));
                p.text(xr.center(), Align2::CENTER_CENTER, "x", fb(12.0), Color32::WHITE);
                if xresp.clicked() { rm = Some(k); } else if resp.on_hover_text("Bấm để mở ảnh").clicked() { open_path(&path); }
            }
        });
        if let Some(k) = rm { imgs.remove(k); }
    }

    // ================= Nhật ký hiện trường =================
    fn site_view(&mut self, ui: &mut egui::Ui, p: &Project) {
        use site::Period;
        let red = Color32::from_rgb(217, 48, 37);
        let (a, b) = self.site_period.range(self.site_day);
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(egui::RichText::new("+ Dán báo cáo mới").color(Color32::WHITE)).fill(PRI)).clicked() {
                self.open(Edit::Report { pj: p.id, r: site::Report::default(), new: true });
            }
            ui.add_space(16.0);
            for (k, n) in [(Period::Day, "Ngày"), (Period::Week, "Tuần"), (Period::Month, "Tháng"), (Period::All, "Toàn bộ")] {
                ui.selectable_value(&mut self.site_period, k, n);
            }
            if self.site_period != Period::All {
                let step = match self.site_period { Period::Day => 1, Period::Week => 7, _ => 0 };
                if ui.button("‹").clicked() {
                    self.site_day = if step > 0 { self.site_day - Duration::days(step) } else { a - Duration::days(1) };
                }
                ui.add(date_btn(&mut self.site_day, "siteday"));
                if ui.button("›").clicked() {
                    self.site_day = if step > 0 { self.site_day + Duration::days(step) } else { b + Duration::days(1) };
                }
                let lbl = match self.site_period {
                    Period::Day => a.format("%d/%m/%Y").to_string(),
                    Period::Month => format!("Tháng {}/{}", a.month(), a.year()),
                    _ => format!("{} – {}", dm(a), b.format("%d/%m/%Y")),
                };
                ui.label(egui::RichText::new(lbl).font(fb(16.0)));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Xuất Excel nhật ký").clicked() {
                    let name = format!("Nhat_ky_hien_truong_{}.xlsx", project_code(&p.name));
                    if let Some(path) = rfd::FileDialog::new().add_filter("XLSX", &["xlsx"]).set_file_name(&name).save_file() {
                        match export::site_excel(p, &path) {
                            Ok(_) => { self.msg = Some((format!("Đã xuất: {}", path.display()), self.now + 3.0)); open_path(&path); }
                            Err(e) => self.msg = Some((format!("Lỗi xuất file: {e}"), self.now + 4.0)),
                        }
                    }
                }
            });
        });
        ui.add_space(6.0);
        let agg = site::aggregate(&p.reports, a, b);
        ui.horizontal_top(|ui| {
            // danh sách báo cáo
            egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).inner_margin(8.0).show(ui, |ui| {
                ui.set_width(290.0);
                ui.vertical(|ui| {
                ui.label(egui::RichText::new(format!("Báo cáo đã nhập ({})", p.reports.len())).font(fb(14.0)));
                egui::ScrollArea::vertical().id_salt("replist").max_height(ui.available_height().max(500.0)).show(ui, |ui| { ui.vertical(|ui| {
                    let mut rs: Vec<&site::Report> = p.reports.iter().collect();
                    rs.sort_by_key(|r| std::cmp::Reverse(r.date));
                    if rs.is_empty() { ui.label(egui::RichText::new("Chưa có báo cáo. Bấm \"+ Dán báo cáo mới\".").color(MUT)); }
                    for r in rs {
                        let inp = r.date.is_some_and(|d| d >= a && d <= b);
                        let (rr, resp) = ui.allocate_exact_size(Vec2::new(274.0, 46.0), Sense::click());
                        let pa = ui.painter();
                        pa.rect_filled(rr, 6.0, if resp.hovered() { Color32::from_rgb(234, 238, 244) } else if inp { PRI2 } else { Color32::TRANSPARENT });
                        let d = r.date.map(|d| format!("{} {}", DOW[d.weekday().num_days_from_monday() as usize], d.format("%d/%m/%Y"))).unwrap_or("(chưa có ngày)".into());
                        pa.text(rr.min + Vec2::new(8.0, 6.0), Align2::LEFT_TOP, d, fb(13.5), TXT);
                        pa.text(rr.min + Vec2::new(8.0, 26.0), Align2::LEFT_TOP, format!("{} người · {} thiết bị · {} công việc", r.labor_total(), r.equip_total(), r.works.len()), fp(12.0), MUT);
                        if !r.all_issues().is_empty() { pa.text(rr.right_top() + Vec2::new(-8.0, 6.0), Align2::RIGHT_TOP, "vướng mắc", fp(11.5), red); }
                        if !r.imgs.is_empty() { pa.text(rr.right_top() + Vec2::new(-8.0, 26.0), Align2::RIGHT_TOP, format!("{} ảnh", r.imgs.len()), fp(11.5), MUT); }
                        if resp.clicked() { self.open(Edit::Report { pj: p.id, r: r.clone(), new: false }); }
                    }
                }); });
                });
            });
            // tổng hợp
            egui::ScrollArea::vertical().id_salt("siteagg").auto_shrink([false, false]).show(ui, |ui| { ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    for (lbl, v, col) in [("Số ngày có báo cáo", agg.days.to_string(), TXT), ("Tổng nhân công (người·ngày)", format!("{}", agg.labor_total), PRI),
                        ("Tổng ca máy / thiết bị", format!("{}", agg.equip_total), PRI), ("Vướng mắc", agg.issues.len().to_string(), if agg.issues.is_empty() { MUT } else { red })] {
                        card(ui, 140.0, |ui| { ui.label(egui::RichText::new(lbl).color(MUT)); ui.label(egui::RichText::new(v).font(fb(22.0)).color(col)); });
                    }
                    if agg.days > 1 {
                        card(ui, 140.0, |ui| { ui.label(egui::RichText::new("Nhân công TB / ngày").color(MUT)); ui.label(egui::RichText::new(format!("{:.1}", agg.labor_total / agg.days as f32)).font(fb(22.0))); });
                    }
                });
                if agg.days == 0 {
                    ui.label(egui::RichText::new("Không có báo cáo trong khoảng thời gian này.").color(MUT));
                    return;
                }
                let one = agg.days == 1;
                ui.add_space(6.0);
                ui.horizontal_top(|ui| {
                    for (title, rows) in [("Nhân lực", &agg.labor), ("Thiết bị, máy móc", &agg.equip)] {
                        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).inner_margin(10.0).show(ui, |ui| {
                            ui.set_min_width(330.0);
                            ui.vertical(|ui| {
                            ui.label(egui::RichText::new(title).font(fb(15.0)));
                            egui::Grid::new(("ag", title)).striped(true).spacing([24.0, 5.0]).show(ui, |ui| {
                                ui.label(egui::RichText::new("Tên").strong());
                                ui.label(egui::RichText::new(if one { "Số lượng" } else { "Tổng (×ngày)" }).strong());
                                if !one { ui.label(egui::RichText::new("Cao nhất/ngày").strong()); }
                                ui.end_row();
                                for (n, tot, mx) in rows {
                                    ui.label(egui::RichText::new(n).color(if n.starts_with(' ') { MUT } else { TXT }));
                                    ui.label(format!("{tot}"));
                                    if !one { ui.label(format!("{mx}")); }
                                    ui.end_row();
                                }
                            });
                            });
                        });
                    }
                });
                ui.add_space(6.0);
                egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).inner_margin(10.0).show(ui, |ui| {
                    ui.label(egui::RichText::new("Công việc & lũy kế").font(fb(15.0)));
                    egui::Grid::new("agw").striped(true).spacing([20.0, 6.0]).show(ui, |ui| {
                        for h in ["Công việc", "Lũy kế", "Tổng", "Đạt", if one { "" } else { "Tăng trong kỳ" }, "Cập nhật"] { ui.label(egui::RichText::new(h).strong()); }
                        ui.end_row();
                        for w in &agg.works {
                            ui.label(&w.desc);
                            ui.label(w.done.map(|x| format!("{x}")).unwrap_or("—".into()));
                            ui.label(w.total.map(|x| format!("{x}")).unwrap_or("—".into()));
                            match w.pct {
                                Some(pc) => { ui.add(egui::ProgressBar::new(pc / 100.0).desired_width(110.0).text(format!("{pc:.0}%"))); }
                                None => { ui.label("—"); }
                            }
                            if one { ui.label(""); } else { ui.label(egui::RichText::new(w.gain.map(|g| format!("+{g}")).unwrap_or("—".into())).color(c(Status::Done.color())).strong()); }
                            ui.label(egui::RichText::new(dm(w.last)).color(MUT));
                            ui.end_row();
                        }
                    });
                });
                if !agg.issues.is_empty() {
                    ui.add_space(6.0);
                    egui::Frame::new().fill(Color32::from_rgb(254, 242, 242)).stroke(Stroke::new(1.0, Color32::from_rgb(248, 200, 200))).corner_radius(6.0).inner_margin(10.0).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new("Vướng mắc, khó khăn, hỏng hóc").font(fb(15.0)).color(red));
                        for (d, t) in &agg.issues {
                            ui.horizontal_top(|ui| {
                                ui.label(egui::RichText::new(d.format("%d/%m").to_string()).strong());
                                ui.add(egui::Label::new(t).wrap_mode(egui::TextWrapMode::Wrap));
                            });
                        }
                    });
                }
                // theo từng ngày
                ui.add_space(6.0);
                egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).inner_margin(10.0).show(ui, |ui| {
                    ui.label(egui::RichText::new("Chi tiết theo ngày").font(fb(15.0)));
                    let mut rs: Vec<&site::Report> = p.reports.iter().filter(|r| r.date.is_some_and(|d| d >= a && d <= b)).collect();
                    rs.sort_by_key(|r| r.date);
                    egui::Grid::new("agd").striped(true).spacing([18.0, 6.0]).show(ui, |ui| {
                        for h in ["Ngày", "Thời tiết", "Nhân lực", "Thiết bị", "Tổng kết", "Kế hoạch"] { ui.label(egui::RichText::new(h).strong()); }
                        ui.end_row();
                        for r in rs {
                            ui.label(r.date.map(|d| d.format("%d/%m").to_string()).unwrap_or_default());
                            ui.label(&r.weather);
                            ui.label(format!("{}", r.labor_total()));
                            ui.label(format!("{}", r.equip_total()));
                            ui.scope(|ui| { ui.set_max_width(320.0); ui.add(egui::Label::new(&r.summary).wrap_mode(egui::TextWrapMode::Wrap)); });
                            ui.scope(|ui| { ui.set_max_width(320.0); ui.add(egui::Label::new(egui::RichText::new(&r.plan).color(MUT)).wrap_mode(egui::TextWrapMode::Wrap)); });
                            ui.end_row();
                        }
                    });
                });
            }); });
        });
    }
    fn quick_add(&mut self, p: &Project) {
        let Some(sec) = p.sections.iter().find(|s| s.kind == Kind::List) else { return };
        let it = Item { start: Some(today()), end: Some(today() + Duration::days(3)), ..Default::default() };
        self.open(Edit::Item { sec: sec.id, it, new: true, kind: Kind::List, quick: true });
    }
    fn new_item(&mut self, s: &Section) {
        let it = if s.kind == Kind::Swatch {
            Item { color: Some([204, 204, 204]), ..Default::default() }
        } else {
            Item { start: Some(today()), end: Some(today() + Duration::days(3)), ..Default::default() }
        };
        self.open(Edit::Item { sec: s.id, it, new: true, kind: s.kind, quick: false });
    }
    fn move_sec(&mut self, d: i32) {
        let cs = self.cur_sec;
        if let Some(p) = self.d.projects.iter_mut().find(|p| p.id == self.cur_proj) {
            if let Some(i) = p.sections.iter().position(|s| s.id == cs) {
                let j = i as i32 + d;
                if j >= 0 && (j as usize) < p.sections.len() {
                    p.sections.swap(i, j as usize);
                    self.dirty = true;
                }
            }
        }
    }

    // ================= Nhân sự =================
    fn people(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Nhân sự");
            ui.label(egui::RichText::new(format!("(thống kê tuần {} – {})", dm(self.week), dm(self.week + Duration::days(6)))).color(MUT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(egui::RichText::new("+ Thêm nhân sự").color(Color32::WHITE)).fill(PRI)).clicked() {
                    self.open(Edit::Person { p: Person { color: PALETTE[self.d.people.len() % 10], ..Default::default() }, new: true });
                }
            });
        });
        ui.add_space(6.0);
        let e = self.week + Duration::days(6);
        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).inner_margin(10.0).show(ui, |ui| {
            egui::Grid::new("ppl").striped(true).spacing([24.0, 10.0]).show(ui, |ui| {
                for h in ["Thứ tự", "", "Họ tên", "Vai trò", "Việc tuần này", "Giờ tuần này", "Đầu việc dự án đang giữ", ""] {
                    ui.label(egui::RichText::new(h).font(fb(13.5)));
                }
                ui.end_row();
                let n = self.d.people.len();
                let mut mv: Option<(usize, usize)> = None;
                for (idx, p) in self.d.people.clone().into_iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.add_enabled(idx > 0, egui::Button::new("Lên").small()).on_hover_text("Lên trên").clicked() { mv = Some((idx, idx - 1)); }
                        if ui.add_enabled(idx + 1 < n, egui::Button::new("Xuống").small()).on_hover_text("Xuống dưới").clicked() { mv = Some((idx, idx + 1)); }
                    });
                    let ts: Vec<&Task> = self.d.tasks.iter().filter(|t| t.person == p.id && t.date >= self.week && t.date <= e).collect();
                    let its = self.d.projects.iter().flat_map(|x| &x.sections).flat_map(|s| &s.items).filter(|i| i.assignees.contains(&p.id) && i.status != Status::Done).count();
                    dot(ui, p.color);
                    ui.label(egui::RichText::new(&p.name).strong());
                    ui.label(&p.role);
                    ui.label(format!("{} ({} xong)", ts.len(), ts.iter().filter(|t| t.status == Status::Done).count()));
                    ui.label(format!("{}h", ts.iter().map(|t| t.hours).sum::<f32>() + 0.0));
                    ui.label(its.to_string());
                    ui.horizontal(|ui| {
                        if ui.small_button("Sửa").clicked() {
                            self.open(Edit::Person { p: p.clone(), new: false });
                        }
                        if ui.small_button("Xem lịch").clicked() {
                            self.cal_person = p.id;
                            self.tab = Tab::Calendar;
                        }
                    });
                    ui.end_row();
                }
                if let Some((a, b)) = mv {
                    self.d.people.swap(a, b);
                    self.dirty = true;
                }
            });
        });
        ui.label(egui::RichText::new("Thứ tự ở đây là thứ tự hàng trong Lịch tuần, danh sách chọn người và báo cáo.").color(MUT));
    }

    // ================= Hộp thoại sửa =================
    fn editor(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.edit.take() else { return };
        let title = match &ed {
            Edit::Task { new, .. } => if *new { "Công việc mới" } else { "Công việc" },
            Edit::Item { kind: Kind::Swatch, .. } => "Mẫu vật liệu / màu",
            Edit::Item { quick: true, .. } => "Thêm nhanh nhiệm vụ",
            Edit::Item { .. } => "Đầu việc",
            Edit::Project { .. } => "Dự án",
            Edit::Person { .. } => "Nhân sự",
            Edit::Section { .. } => "Hạng mục",
            Edit::Report { .. } => "Báo cáo hiện trường",
        };
        let mut close = false;
        let mut ok = false;
        let mut del = false;
        let mut extra: Option<Act> = None;
        let to_cal = false;
        let people: Vec<(u64, String)> = self.d.people.iter().map(|p| (p.id, p.name.clone())).collect();
        let projs: Vec<(u64, String)> = self.d.projects.iter().map(|p| (p.id, p.name.clone())).collect();
        let res_dir: Option<std::path::PathBuf> = match &ed {
            Edit::Item { sec, kind: Kind::List, .. } => self.d.projects.iter().find(|p| p.sections.iter().any(|s| s.id == *sec)).map(|p| result_dir(&p.name)),
            _ => None,
        };
        let rep_dir: Option<std::path::PathBuf> = match &ed {
            Edit::Report { pj, .. } => self.d.project(*pj).map(|p| result_dir(&p.name).join("Nhat ky hien truong")),
            _ => None,
        };
        let pasted: Vec<std::sync::Arc<egui::ColorImage>> = if res_dir.is_some() || rep_dir.is_some() {
            ctx.input(|i| i.events.iter().filter_map(|e| if let egui::Event::PasteImage(im) = e { Some(im.clone()) } else { None }).collect())
        } else { vec![] };
        let dropped: Vec<std::path::PathBuf> = if res_dir.is_some() || rep_dir.is_some() { ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect()) } else { vec![] };
        let cur_secs: Vec<(u64, String)> = self.d.project(self.cur_proj).map(|p| p.sections.iter().filter(|s| s.kind == Kind::List).map(|s| (s.id, s.title.clone())).collect()).unwrap_or_default();
        let is_new = matches!(&ed, Edit::Report { new: true, .. } | Edit::Task { new: true, .. } | Edit::Item { new: true, .. } | Edit::Project { new: true, .. } | Edit::Person { new: true, .. } | Edit::Section { new: true, .. });

        // nền mờ
        egui::Area::new(Id::new("mask")).order(egui::Order::Middle).fixed_pos(Pos2::ZERO).show(ctx, |ui| {
            let r = ctx.content_rect();
            ui.painter().rect_filled(r, 0.0, Color32::from_black_alpha(90));
            if ui.allocate_rect(r, Sense::click()).clicked() {
                close = true;
            }
        });
        egui::Window::new(title).order(egui::Order::Foreground).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(560.0).max_height(ctx.content_rect().height() - 80.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(ctx.content_rect().height() - 180.0).show(ui, |ui| {
                ui.set_width(540.0);
                egui::Grid::new("edgrid").num_columns(2).spacing([12.0, 8.0]).min_col_width(110.0).show(ui, |ui| {
                    match &mut ed {
                        Edit::Report { r, .. } => {
                            row(ui, "Ngày báo cáo", |ui| {
                                opt_date(ui, "rpd", &mut r.date);
                                if r.date.is_none() {
                                    ui.label(egui::RichText::new("(tự đọc từ nội dung)").color(MUT));
                                }
                            });
                        }
                        Edit::Task { t, repeat, new, .. } => {
                            row(ui, "Tên công việc", |ui| { ui.add(egui::TextEdit::singleline(&mut t.title).desired_width(380.0)).request_focus_once(ui); });
                            row(ui, "Dự án", |ui| combo(ui, "tpj", &mut t.project, &projs, "— Việc chung —"));
                            row(ui, "Ngày", |ui| { ui.add(date_btn(&mut t.date, "td")); });
                            row(ui, "Giờ bắt đầu", |ui| time_combo(ui, &mut t.start_min));
                            row(ui, "Số giờ", |ui| { ui.add(egui::DragValue::new(&mut t.hours).range(0.0..=24.0).speed(0.25).suffix(" giờ")); });
                            row(ui, "Trạng thái", |ui| status_combo(ui, &mut t.status));
                            if *new {
                                row(ui, "Lặp lại", |ui| {
                                    egui::ComboBox::from_id_salt("rep").width(300.0).selected_text(["Không", "Các ngày còn lại trong tuần (T2–T6)", "Hằng ngày 7 ngày tới", "Hằng tuần, 4 tuần tới"][*repeat as usize]).show_ui(ui, |ui| {
                                        for (k, s) in ["Không", "Các ngày còn lại trong tuần (T2–T6)", "Hằng ngày 7 ngày tới", "Hằng tuần, 4 tuần tới"].iter().enumerate() {
                                            ui.selectable_value(repeat, k as u8, *s);
                                        }
                                    });
                                });
                            }
                        }
                        Edit::Item { it, kind, sec, quick, .. } => {
                            if *quick {
                                row(ui, "Thuộc khâu", |ui| {
                                    let cur = cur_secs.iter().find(|(i, _)| i == sec).map(|(_, t)| t.clone()).unwrap_or_default();
                                    egui::ComboBox::from_id_salt("qsec").width(300.0).selected_text(cur).show_ui(ui, |ui| {
                                        for (i, t) in &cur_secs {
                                            ui.selectable_value(sec, *i, t);
                                        }
                                    });
                                });
                            }
                            row(ui, "Tên", |ui| { ui.add(egui::TextEdit::singleline(&mut it.title).desired_width(380.0)).request_focus_once(ui); });
                            if *kind == Kind::Swatch {
                                row(ui, "Mã màu / mẫu", |ui| {
                                    if ui.add(egui::TextEdit::singleline(&mut it.code).hint_text("RAL 7035, NCS, mã hãng...").desired_width(380.0)).changed() {
                                        // gõ đúng mã RAL thì tự lấy màu
                                        let q = it.code.to_lowercase().replace("ral", "").replace(' ', "");
                                        if q.len() == 4 {
                                            if let Some((_, rgb, _)) = ral::RAL.iter().find(|(c, _, _)| c[4..] == q) { it.color = Some(*rgb); }
                                        }
                                    }
                                });
                                row(ui, "Màu", |ui| {
                                    let mut col = it.color.unwrap_or([204, 204, 204]);
                                    if ui.color_edit_button_srgb(&mut col).changed() { it.color = Some(col); }
                                    if it.color.is_some() && ui.small_button("Không màu").clicked() { it.color = None; }
                                });
                                row(ui, "Ảnh mẫu", |ui| {
                                    if ui.button("Chọn ảnh…").clicked() {
                                        if let Some(f) = rfd::FileDialog::new().add_filter("Ảnh", &["jpg", "jpeg", "png"]).pick_file() {
                                            let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("jpg").to_lowercase();
                                            let name = format!("{}_{}.{}", it.id.max(1), chrono::Local::now().timestamp(), ext);
                                            let _ = std::fs::create_dir_all(img_dir());
                                            if std::fs::copy(&f, img_dir().join(&name)).is_ok() { it.img = name; }
                                        }
                                    }
                                    if !it.img.is_empty() {
                                        ui.label(egui::RichText::new(&it.img).color(MUT));
                                        if ui.small_button("Bỏ ảnh").clicked() { it.img.clear(); }
                                    }
                                });
                                row(ui, "Vị trí sử dụng", |ui| { ui.add(egui::TextEdit::singleline(&mut it.location).desired_width(380.0)); });
                            } else {
                                row(ui, "Bắt đầu", |ui| opt_date(ui, "is", &mut it.start));
                                row(ui, "Kết thúc", |ui| opt_date(ui, "ie", &mut it.end));
                                row(ui, "Tiến độ", |ui| { ui.add(egui::Slider::new(&mut it.progress, 0.0..=100.0).step_by(5.0).suffix(" %")); });
                                row(ui, "Giờ làm mỗi ngày", |ui| {
                                    time_combo(ui, &mut it.start_min);
                                    if it.start_min.is_some() {
                                        ui.add(egui::DragValue::new(&mut it.hours).range(0.25..=24.0).speed(0.25).suffix(" giờ"));
                                        if it.hours <= 0.0 { it.hours = 1.0; }
                                    }
                                });
                            }
                            row(ui, "Trạng thái", |ui| status_combo(ui, &mut it.status));
                        }
                        Edit::Project { p, .. } => {
                            row(ui, "Tên dự án", |ui| { ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(380.0)).request_focus_once(ui); });
                            row(ui, "Chủ đầu tư", |ui| { ui.add(egui::TextEdit::singleline(&mut p.client).desired_width(380.0)); });
                            row(ui, "Màu", |ui| { ui.color_edit_button_srgb(&mut p.color); });
                        }
                        Edit::Person { p, .. } => {
                            row(ui, "Họ tên", |ui| { ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(380.0)).request_focus_once(ui); });
                            row(ui, "Vai trò", |ui| { ui.add(egui::TextEdit::singleline(&mut p.role).desired_width(380.0)); });
                            row(ui, "Màu", |ui| { ui.color_edit_button_srgb(&mut p.color); });
                        }
                        Edit::Section { s, .. } => {
                            row(ui, "Tên hạng mục", |ui| { ui.add(egui::TextEdit::singleline(&mut s.title).hint_text("vd: Hồ sơ nghiệm thu").desired_width(380.0)).request_focus_once(ui); });
                            row(ui, "Dạng", |ui| {
                                ui.radio_value(&mut s.kind, Kind::List, "Danh sách đầu việc");
                                ui.radio_value(&mut s.kind, Kind::Swatch, "Ô mẫu (màu / vật liệu)");
                            });
                        }
                    }
                });
                match &mut ed {
                    Edit::Report { r, .. } => {
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new("Nội dung báo cáo — dán nguyên văn từ Zalo / Teams (Ctrl+V)").color(MUT));
                        ui.add(egui::TextEdit::multiline(&mut r.raw).desired_rows(14).desired_width(f32::INFINITY)
                            .hint_text("BÁO CÁO CV: Ngày 7/12/2026\n1: Nhân lực:\n- CHT : 01\n- Công nhân: 14\n2: Thiết bị, máy móc:\n- Xe cẩu 15 tấn : 01\n4: công việc:\n- Lắp đặt lam trục 35→36 : lũy kế 8/20 đạt 5%\n…"));
                        // xem trước kết quả đọc
                        let mut pv = r.clone();
                        site::parse_into(&mut pv, today().year());
                        egui::Frame::new().fill(Color32::from_rgb(244, 248, 255)).corner_radius(6.0).inner_margin(8.0).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(egui::RichText::new("Phần mềm đọc được:").font(fb(13.5)));
                            ui.label(format!("Ngày: {}   ·   Thời gian: {}   ·   Thời tiết: {}", pv.date.map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or("(chưa thấy — chọn ngày ở trên)".into()), pv.time, pv.weather));
                            let fmt = |v: &[site::Count]| v.iter().map(|c| format!("{}{} {}", if c.sub { "→ " } else { "" }, c.name, c.qty)).collect::<Vec<_>>().join(", ");
                            ui.label(format!("Nhân lực ({} người): {}", pv.labor_total(), fmt(&pv.labor)));
                            ui.label(format!("Thiết bị ({}): {}", pv.equip_total(), fmt(&pv.equip)));
                            ui.label(format!("Công việc: {} dòng", pv.works.len()));
                            for w in &pv.works {
                                let lk = match (w.done, w.total) { (Some(a), Some(b)) => format!("  — lũy kế {a}/{b}"), (Some(a), None) => format!("  — lũy kế {a}"), _ => String::new() };
                                ui.label(egui::RichText::new(format!("   • {}{}{}", w.desc, lk, w.pct.map(|p| format!(" ({p:.0}%)")).unwrap_or_default())).color(TXT));
                            }
                            if !pv.plan.is_empty() { ui.label(format!("Kế hoạch: {}", pv.plan.replace('\n', " / "))); }
                            if !pv.issues_auto.is_empty() { ui.label(egui::RichText::new(format!("Vướng mắc trong báo cáo: {}", pv.issues_auto)).color(Color32::from_rgb(217, 48, 37))); }
                        });
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Vướng mắc, khó khăn, hỏng hóc (ghi thêm)").color(MUT));
                        ui.add(egui::TextEdit::multiline(&mut r.issues).desired_rows(3).desired_width(f32::INFINITY).hint_text("vd: Xe cẩu 15T hỏng thủy lực, chờ sửa; thiếu bulong M16…"));
                        if let Some(dir) = &rep_dir {
                            self.image_strip(ui, &mut r.imgs, dir, pasted.clone(), dropped.clone(), "Ảnh hiện trường");
                        }
                    }
                    Edit::Task { sel, .. } => {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Nhân sự (tích chọn được nhiều người — mỗi người sẽ có 1 việc trong lịch)").color(MUT));
                        people_picker(ui, "tp", sel, &people);
                    }
                    Edit::Item { it, kind: Kind::Swatch, .. } => {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Tìm màu RAL (gõ mã như 7024 hoặc tên tiếng Anh, Enter để chọn màu đầu tiên)").color(MUT));
                        ral_picker(ui, it);
                    }
                    Edit::Item { it, kind: Kind::List, .. } => {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Phụ trách (tích chọn được nhiều người)").color(MUT));
                        people_picker(ui, "ia", &mut it.assignees, &people);
                        if let Some(dir) = &res_dir {
                            self.result_ui(ui, it, dir, pasted.clone(), dropped.clone());
                        }
                    }
                    _ => {}
                }
                let (fields, note) = match &mut ed {
                    Edit::Task { t, .. } => (Some(&mut t.fields), Some(&mut t.note)),
                    Edit::Item { it, .. } => (Some(&mut it.fields), Some(&mut it.note)),
                    _ => (None, None),
                };
                if let Some(fs) = fields {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Thông tin thêm (tự đặt tên trường)").color(MUT));
                    let mut rm = None;
                    for (k, f) in fs.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut f.k).hint_text("Tên trường").desired_width(170.0));
                            ui.add(egui::TextEdit::singleline(&mut f.v).hint_text("Giá trị").desired_width(300.0));
                            if ui.small_button("x").clicked() { rm = Some(k); }
                        });
                    }
                    if let Some(k) = rm { fs.remove(k); }
                    ui.horizontal(|ui| {
                        if ui.small_button("+ Thêm trường").clicked() { fs.push(Field::default()); }
                        ui.label(egui::RichText::new("vd: Số bản vẽ, Khối lượng, Đơn vị, Link file…").color(MUT).size(12.5));
                    });
                }
                if let Some(n) = note {
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("Ghi chú").color(MUT));
                    ui.add(egui::TextEdit::multiline(n).desired_rows(3).desired_width(f32::INFINITY));
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                if !is_new {
                    let txt = if self.del_armed { "Bấm lần nữa để XÓA" } else { "Xóa" };
                    if ui.add(egui::Button::new(egui::RichText::new(txt).color(Color32::from_rgb(197, 34, 31)))).clicked() {
                        if self.del_armed { del = true; } else { self.del_armed = true; }
                    }
                    match &ed {
                        Edit::Task { t, .. } => {
                            if ui.button("Nhân bản sang hôm sau").clicked() {
                                extra = Some(Act::MoveTask { id: t.id, person: t.person, date: t.date + Duration::days(1), copy: true, from_p: t.person, from_d: t.date });
                            }
                        }
                        _ => {}
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(egui::RichText::new("  Lưu  ").color(Color32::WHITE)).fill(PRI)).clicked() { ok = true; }
                    if ui.button("Hủy").clicked() { close = true; }
                });
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) { close = true; }
            if ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.ctrl) { ok = true; }
        });

        if del {
            match &ed {
                Edit::Task { t, .. } => self.d.tasks.retain(|x| x.id != t.id),
                Edit::Item { it, .. } => { for p in &mut self.d.projects { for s in &mut p.sections { s.items.retain(|x| x.id != it.id); } } }
                Edit::Project { p, .. } => self.d.projects.retain(|x| x.id != p.id),
                Edit::Person { p, .. } => {
                    self.d.people.retain(|x| x.id != p.id);
                    for t in &mut self.d.tasks { if t.person == p.id { t.person = 0; } }
                }
                Edit::Section { s, .. } => { for p in &mut self.d.projects { p.sections.retain(|x| x.id != s.id); } }
                Edit::Report { pj, r, .. } => { if let Some(p) = self.d.projects.iter_mut().find(|p| p.id == *pj) { p.reports.retain(|x| x.id != r.id); } }
            }
            self.dirty = true;
            self.fix_sec();
            return;
        }
        if ok || to_cal {
            match ed {
                Edit::Task { mut t, new, repeat, sel } => {
                    if t.title.trim().is_empty() { t.title = "(không tên)".into(); }
                    t.person = sel.first().copied().unwrap_or(0);
                    for who in sel.iter().skip(1) {
                        let id = self.d.nid();
                        self.d.tasks.push(Task { id, person: *who, ..t.clone() });
                    }
                    if new {
                        t.id = self.d.nid();
                        let base = t.clone();
                        self.d.tasks.push(t);
                        let mut dates = vec![];
                        match repeat {
                            1 => { let mut d = base.date + Duration::days(1); while d.weekday().num_days_from_monday() < 5 { dates.push(d); d += Duration::days(1); } }
                            2 => for k in 1..7 { dates.push(base.date + Duration::days(k)); },
                            3 => for k in 1..=4 { dates.push(base.date + Duration::days(7 * k)); },
                            _ => {}
                        }
                        for d in dates {
                            let id = self.d.nid();
                            self.d.tasks.push(Task { id, date: d, status: Status::Todo, ..base.clone() });
                        }
                    } else if let Some(x) = self.d.tasks.iter_mut().find(|x| x.id == t.id) {
                        *x = t;
                    }
                }
                Edit::Item { sec, mut it, new, kind, .. } => {
                    if it.title.trim().is_empty() { it.title = "(không tên)".into(); }
                    it.assignee = it.assignees.first().copied().unwrap_or(0);
                    if kind == Kind::List {
                        if let (Some(s), Some(e)) = (it.start, it.end) { if e < s { it.end = Some(s); } }
                        if it.status == Status::Done { it.progress = 100.0; }
                    }
                    if to_cal {
                        let pj = self.d.projects.iter().find(|p| p.sections.iter().any(|s| s.id == sec)).map(|p| p.id).unwrap_or(0);
                        for who in it.assignees.clone() { let id = self.d.nid(); self.d.tasks.push(Task { id, title: it.title.clone(), person: who, project: pj, date: it.start.unwrap_or(today()), start_min: Some(8 * 60), hours: 4.0, ..Default::default() }); }
                        self.toast(ctx, "Đã thêm vào lịch tuần");
                    }
                    self.tex.remove(&it.img);
                    if new {
                        it.id = self.d.nid();
                        if let Some(s) = self.d.projects.iter_mut().flat_map(|p| p.sections.iter_mut()).find(|s| s.id == sec) { s.items.push(it); }
                    } else if let Some(x) = self.item_mut(it.id) {
                        *x = it;
                    }
                }
                Edit::Project { mut p, new } => {
                    if new {
                        p.id = self.d.nid();
                        p.sections = self.d.default_sections();
                        self.cur_proj = p.id;
                        self.cur_sec = u64::MAX;
                        self.tab = Tab::Projects;
                        self.d.projects.push(p);
                    } else if let Some(x) = self.d.projects.iter_mut().find(|x| x.id == p.id) {
                        x.name = p.name; x.client = p.client; x.color = p.color;
                    }
                }
                Edit::Person { mut p, new } => {
                    if p.name.trim().is_empty() { p.name = "(không tên)".into(); }
                    if new { p.id = self.d.nid(); self.d.people.push(p); }
                    else if let Some(x) = self.d.people.iter_mut().find(|x| x.id == p.id) { *x = p; }
                }
                Edit::Report { pj, mut r, new } => {
                    site::parse_into(&mut r, today().year());
                    if new { r.id = self.d.nid(); }
                    if let Some(d) = r.date { self.site_day = d; }
                    if let Some(p) = self.d.projects.iter_mut().find(|p| p.id == pj) {
                        match p.reports.iter_mut().find(|x| x.id == r.id) {
                            Some(x) => *x = r,
                            None => p.reports.push(r),
                        }
                        p.reports.sort_by_key(|x| x.date);
                    }
                }
                Edit::Section { mut s, new } => {
                    if s.title.trim().is_empty() { s.title = "Hạng mục mới".into(); }
                    if new {
                        s.id = self.d.nid();
                        self.cur_sec = s.id;
                        if let Some(p) = self.d.projects.iter_mut().find(|p| p.id == self.cur_proj) { p.sections.push(s); }
                    } else if let Some(x) = self.d.projects.iter_mut().flat_map(|p| p.sections.iter_mut()).find(|x| x.id == s.id) {
                        x.title = s.title; x.kind = s.kind;
                    }
                }
            }
            self.dirty = true;
            self.fix_sec();
            return;
        }
        if let Some(a) = extra {
            self.acts.push(a);
            self.toast(ctx, "Đã nhân bản sang ngày hôm sau");
            return;
        }
        if !close {
            self.edit = Some(ed);
        }
    }

    fn undo_redo(&mut self, ctx: &egui::Context, redo: bool) {
        if self.edit.is_some() || self.drag.is_some() { return; }
        let (from, to) = if redo { (&mut self.redo, &mut self.undo) } else { (&mut self.undo, &mut self.redo) };
        let Some(prev) = from.pop() else { return };
        to.push(std::mem::replace(&mut self.d, prev));
        self.snap = self.d.clone();
        self.tex.clear();
        self.fix_sec();
        let _ = model::save(&self.d);
        self.toast(ctx, if redo { "Đã làm lại" } else { "Đã hoàn tác" });
    }
    fn do_checklist(&mut self, ctx: &egui::Context, pdf: bool) {
        let n = export::samples(&self.d).len();
        if n == 0 {
            self.toast(ctx, "Chưa có mẫu nào trong các hạng mục dạng ô mẫu");
            return;
        }
        let (ext, name) = if pdf { ("pdf", "Checklist_Mau.pdf") } else { ("xlsx", "Checklist_Mau.xlsx") };
        let Some(path) = rfd::FileDialog::new().add_filter(ext.to_uppercase(), &[ext]).set_file_name(name).save_file() else { return };
        let r = if pdf { export::checklist_pdf(&self.d, &path) } else { export::checklist_excel(&self.d, &path) };
        match r {
            Ok(_) => {
                self.toast(ctx, format!("Đã xuất {n} mẫu: {}", path.display()));
                #[cfg(windows)]
                { let _ = std::process::Command::new("explorer").arg(&path).spawn(); }
            }
            Err(e) => self.toast(ctx, format!("Lỗi xuất file: {e}")),
        }
    }
    fn do_export(&mut self, ctx: &egui::Context, pdf: bool) {
        let (ext, name) = if pdf { ("pdf", "BaoCao_CongViec.pdf") } else { ("xlsx", "BaoCao_CongViec.xlsx") };
        let Some(path) = rfd::FileDialog::new().add_filter(ext.to_uppercase(), &[ext]).set_file_name(name).save_file() else { return };
        let r = if pdf { export::pdf(&self.d, self.week, &path) } else { export::excel(&self.d, &path) };
        match r {
            Ok(_) => {
                self.toast(ctx, format!("Đã xuất: {}", path.display()));
                #[cfg(windows)]
                { let _ = std::process::Command::new("explorer").arg(&path).spawn(); }
            }
            Err(e) => self.toast(ctx, format!("Lỗi xuất file: {e}")),
        }
    }
}

// ================= Tiện ích giao diện =================
fn dot(ui: &mut egui::Ui, col: Rgb) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
    ui.painter().circle_filled(r.center(), 5.0, c(col));
}
fn logo(ui: &mut egui::Ui, sz: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(sz), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, sz * 0.2, PRI);
    let top = Rect::from_min_max(r.min, Pos2::new(r.max.x, r.min.y + sz * 0.3));
    p.rect_filled(top, CornerRadius { nw: (sz * 0.2) as u8, ne: (sz * 0.2) as u8, sw: 0, se: 0 }, Color32::from_rgb(21, 87, 176));
    let w = Stroke::new(sz * 0.1, Color32::WHITE);
    let c0 = r.min + Vec2::new(sz * 0.27, sz * 0.62);
    p.line_segment([c0, c0 + Vec2::new(sz * 0.15, sz * 0.14)], w);
    p.line_segment([c0 + Vec2::new(sz * 0.15, sz * 0.14), c0 + Vec2::new(sz * 0.47, sz * -0.18)], w);
}
fn card(ui: &mut egui::Ui, w: f32, f: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(8.0).inner_margin(12.0).show(ui, |ui| {
        ui.set_width(w);
        ui.vertical(|ui| f(ui));
    });
}
fn pill(p: &egui::Painter, rb: Pos2, st: Status) {
    let g = p.layout_no_wrap(st.vn().to_string(), fp(11.5), c(st.color()));
    let r = Rect::from_min_max(rb - g.size() - Vec2::new(14.0, 4.0), rb);
    p.rect_filled(r, 9.0, Color32::from_white_alpha(235));
    p.galley(r.min + Vec2::new(7.0, 2.0), g, TXT);
}
fn row(ui: &mut egui::Ui, label: &str, f: impl FnOnce(&mut egui::Ui)) {
    ui.label(egui::RichText::new(label).color(MUT));
    ui.horizontal(f);
    ui.end_row();
}
fn combo(ui: &mut egui::Ui, id: &str, v: &mut u64, items: &[(u64, String)], none: &str) {
    let cur = items.iter().find(|(i, _)| i == v).map(|(_, n)| n.clone()).unwrap_or(none.into());
    egui::ComboBox::from_id_salt(id).width(300.0).selected_text(cur).show_ui(ui, |ui| {
        ui.selectable_value(v, 0, none);
        for (i, n) in items {
            ui.selectable_value(v, *i, n);
        }
    });
}
fn fold_vn(s: &str) -> String {
    const SRC: &str = "àáạảãâầấậẩẫăằắặẳẵèéẹẻẽêềếệểễìíịỉĩòóọỏõôồốộổỗơờớợởỡùúụủũưừứựửữỳýỵỷỹđ";
    const DST: &str = "aaaaaaaaaaaaaaaaaeeeeeeeeeeeiiiiiooooooooooooooooouuuuuuuuuuuyyyyyd";
    s.to_lowercase().chars().map(|c| SRC.chars().position(|x| x == c).and_then(|i| DST.chars().nth(i)).unwrap_or(c)).collect()
}
/// Chọn nhiều nhân sự: ô tìm theo tên (gõ không dấu được) + danh sách ô tích.
fn people_picker(ui: &mut egui::Ui, id: &str, sel: &mut Vec<u64>, people: &[(u64, String)]) {
    ui.vertical(|ui| {
        let key = Id::new(("pp_search", id));
        let mut q: String = ui.ctx().data(|d| d.get_temp(key)).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut q).hint_text("Tìm theo tên…").desired_width(220.0));
            if !sel.is_empty() {
                ui.label(egui::RichText::new(format!("Đã chọn {}", sel.len())).color(PRI));
                if ui.small_button("Bỏ chọn hết").clicked() { sel.clear(); }
            }
        });
        let fq = fold_vn(q.trim());
        egui::Frame::new().stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).inner_margin(6.0).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt(("pp", id)).max_height(170.0).show(ui, |ui| {
                ui.set_width(360.0);
                // người đã chọn lên đầu
                let mut list: Vec<&(u64, String)> = people.iter().filter(|(_, n)| fq.is_empty() || fold_vn(n).contains(&fq)).collect();
                list.sort_by_key(|(i, _)| !sel.contains(i));
                if list.is_empty() { ui.label(egui::RichText::new("Không tìm thấy").color(MUT)); }
                for (pid, name) in list {
                    let mut on = sel.contains(pid);
                    if ui.checkbox(&mut on, name).changed() {
                        if on { sel.push(*pid); } else { sel.retain(|x| x != pid); }
                    }
                }
            });
        });
        ui.ctx().data_mut(|d| d.insert_temp(key, q));
    });
}
fn ral_picker(ui: &mut egui::Ui, it: &mut Item) {
    let key = Id::new("ral_search");
    let mut q: String = ui.ctx().data(|d| d.get_temp(key)).unwrap_or_default();
    let resp = ui.add(egui::TextEdit::singleline(&mut q).hint_text("vd: 7024, 9005, graphite…").desired_width(260.0));
    let found = ral::search(&q);
    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let mut pick = if enter { found.first().copied() } else { None };
    egui::Frame::new().stroke(Stroke::new(1.0, LINE)).corner_radius(6.0).inner_margin(6.0).show(ui, |ui| {
        egui::ScrollArea::vertical().id_salt("ralsa").max_height(190.0).show(ui, |ui| {
            ui.set_width(500.0);
            if found.is_empty() {
                ui.label(egui::RichText::new("Không có mã RAL này").color(MUT));
            }
            for (k, e) in found.iter().enumerate() {
                let (code, rgb, name) = **e;
                let cur = it.color == Some(rgb) && it.code.eq_ignore_ascii_case(code);
                let (r, resp) = ui.allocate_exact_size(Vec2::new(500.0, 26.0), Sense::click());
                let p = ui.painter();
                if cur { p.rect_filled(r, 4.0, PRI2); } else if resp.hovered() || (k == 0 && !q.trim().is_empty()) { p.rect_filled(r, 4.0, Color32::from_rgb(241, 243, 244)); }
                let sw = Rect::from_min_size(r.min + Vec2::new(4.0, 4.0), Vec2::new(46.0, 18.0));
                p.rect_filled(sw, 3.0, c(rgb));
                p.rect_stroke(sw, 3.0, Stroke::new(1.0, LINE), StrokeKind::Inside);
                p.text(r.min + Vec2::new(60.0, 13.0), Align2::LEFT_CENTER, code, fb(13.5), TXT);
                p.text(r.min + Vec2::new(140.0, 13.0), Align2::LEFT_CENTER, name, fp(13.0), MUT);
                if resp.clicked() { pick = Some(*e); }
            }
        });
    });
    if let Some((code, rgb, _)) = pick {
        it.color = Some(*rgb);
        it.code = code.to_string();
    }
    ui.ctx().data_mut(|d| d.insert_temp(key, q));
}
fn status_combo(ui: &mut egui::Ui, s: &mut Status) {
    for st in Status::ALL {
        ui.selectable_value(s, st, egui::RichText::new(st.vn()).color(c(st.color())));
    }
}
fn time_combo(ui: &mut egui::Ui, v: &mut Option<u32>) {
    let cur = v.map(hm).unwrap_or("Không đặt giờ".into());
    egui::ComboBox::from_id_salt("time").selected_text(cur).height(300.0).show_ui(ui, |ui| {
        ui.selectable_value(v, None, "Không đặt giờ");
        for m in (6 * 60..22 * 60).step_by(15) {
            ui.selectable_value(v, Some(m), hm(m));
        }
    });
}
fn opt_date(ui: &mut egui::Ui, id: &str, v: &mut Option<NaiveDate>) {
    let mut on = v.is_some();
    if ui.checkbox(&mut on, "").changed() {
        *v = if on { Some(today()) } else { None };
    }
    if let Some(d) = v {
        ui.add(date_btn(d, id));
    } else {
        ui.label(egui::RichText::new("(không đặt)").color(MUT));
    }
}
struct DateBtn<'a>(&'a mut NaiveDate, &'a str);
fn date_btn<'a>(d: &'a mut NaiveDate, id: &'a str) -> DateBtn<'a> {
    DateBtn(d, id)
}
impl egui::Widget for DateBtn<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let mut j = jiff::civil::date(self.0.year() as i16, self.0.month() as i8, self.0.day() as i8);
        let r = ui.add(egui_extras::DatePickerButton::new(&mut j).id_salt(self.1).format("%d/%m/%Y").show_icon(false));
        if let Some(n) = NaiveDate::from_ymd_opt(j.year() as i32, j.month() as u32, j.day() as u32) {
            *self.0 = n;
        }
        r
    }
}
trait FocusOnce {
    fn request_focus_once(self, ui: &egui::Ui);
}
impl FocusOnce for egui::Response {
    fn request_focus_once(self, ui: &egui::Ui) {
        let key = Id::new("focus_once");
        let seen = ui.ctx().data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
        if !seen {
            self.request_focus();
            ui.ctx().data_mut(|d| d.insert_temp(key, true));
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        self.now = ctx.input(|i| i.time);
        if self.edit.is_none() {
            ctx.data_mut(|d| d.remove::<bool>(Id::new("focus_once")));
            if !ctx.egui_wants_keyboard_input() {
                let (z, y) = ctx.input(|i| {
                    let m = i.modifiers.command;
                    (m && !i.modifiers.shift && i.key_pressed(egui::Key::Z), m && (i.key_pressed(egui::Key::Y) || (i.modifiers.shift && i.key_pressed(egui::Key::Z))))
                });
                if z { self.undo_redo(ctx, false); }
                if y { self.undo_redo(ctx, true); }
            }
        }
        egui::Panel::top("top").frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(egui::Margin::symmetric(14, 8)).stroke(Stroke::new(1.0, LINE))).show_inside(root, |ui| {
            ui.horizontal(|ui| {
                logo(ui, 26.0);
                ui.label(egui::RichText::new("Quản lý công việc").font(fb(18.0)).color(PRI));
                ui.add_space(16.0);
                for (t, n) in [(Tab::Overview, "Tổng quan"), (Tab::Projects, "Dự án"), (Tab::Week, "Lịch tuần nhân sự"), (Tab::Calendar, "Lịch theo giờ"), (Tab::People, "Nhân sự")] {
                    let on = self.tab == t;
                    let b = egui::Button::new(egui::RichText::new(n).color(if on { PRI } else { MUT }).font(if on { fb(14.5) } else { fp(14.5) }))
                        .fill(if on { PRI2 } else { Color32::TRANSPARENT }).stroke(Stroke::NONE).corner_radius(16.0);
                    if ui.add(b).clicked() {
                        self.tab = t;
                        self.fix_sec();
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.menu_button("Checklist mẫu", |ui| {
                        ui.label(egui::RichText::new("Tất cả mẫu màu / vật liệu / đèn của các dự án").color(MUT));
                        if ui.button("Xuất Excel (có ô tích mua hàng, họa sĩ)").clicked() { ui.close(); self.do_checklist(ctx, false); }
                        if ui.button("Xuất PDF (in / gửi)").clicked() { ui.close(); self.do_checklist(ctx, true); }
                    });
                    if ui.button("Xuất PDF").clicked() { self.do_export(ctx, true); }
                    if ui.button("Xuất Excel").clicked() { self.do_export(ctx, false); }
                    ui.separator();
                    let can_r = !self.redo.is_empty();
                    if ui.add_enabled(can_r, egui::Button::new("Làm lại")).on_hover_text("Ctrl+Y").clicked() { self.undo_redo(ctx, true); }
                    let can_u = !self.undo.is_empty();
                    if ui.add_enabled(can_u, egui::Button::new("Hoàn tác")).on_hover_text(format!("Ctrl+Z — còn {} bước", self.undo.len())).clicked() { self.undo_redo(ctx, false); }
                    ui.separator();
                });
            });
        });
        if self.tab == Tab::Projects {
            egui::Panel::left("pjlist").resizable(false).exact_size(240.0).frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(10.0).stroke(Stroke::new(1.0, LINE))).show_inside(root, |ui| {
                if ui.add_sized([220.0, 32.0], egui::Button::new(egui::RichText::new("+ Dự án mới").color(Color32::WHITE)).fill(PRI)).clicked() {
                    self.open(Edit::Project { p: Project { color: PALETTE[self.d.projects.len() % 10], name: "Dự án mới".into(), ..Default::default() }, new: true });
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for p in &self.d.projects {
                        let on = p.id == self.cur_proj;
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(220.0, 34.0), Sense::click_and_drag());
                        if resp.drag_started() {
                            self.drag = Some(Drag { k: DK::Proj, id: p.id, off: Vec2::ZERO, from_p: 0, from_d: today() });
                        }
                        let pa = ui.painter();
                        if let Some(dr) = self.drag.as_ref().filter(|d| d.k == DK::Proj) {
                            if dr.id != p.id {
                                let zone = Rect::from_min_max(r.min - Vec2::new(0.0, 3.0), Pos2::new(r.max.x, r.center().y));
                                let zone2 = Rect::from_min_max(Pos2::new(r.min.x, r.center().y), r.max + Vec2::new(0.0, 3.0));
                                self.drops.push((zone, DropT::ProjBefore(p.id)));
                                self.drops.push((zone2, DropT::ProjAfter(p.id)));
                                let q = ui.ctx().pointer_latest_pos().unwrap_or_default();
                                if zone.contains(q) { pa.line_segment([r.left_top(), r.right_top()], Stroke::new(3.0, PRI)); }
                                if zone2.contains(q) { pa.line_segment([r.left_bottom(), r.right_bottom()], Stroke::new(3.0, PRI)); }
                            }
                        }
                        let dragging_me = self.drag.as_ref().is_some_and(|d| d.k == DK::Proj && d.id == p.id);
                        if dragging_me { pa.rect_stroke(r, 6.0, Stroke::new(1.0, PRI), StrokeKind::Inside); }
                        if on { pa.rect_filled(r, 6.0, PRI2); } else if resp.hovered() { pa.rect_filled(r, 6.0, Color32::from_rgb(241, 243, 244)); }
                        pa.circle_filled(r.left_center() + Vec2::new(12.0, 0.0), 5.0, c(p.color));
                        pa.with_clip_rect(Rect::from_min_max(r.min, Pos2::new(r.max.x - 6.0, r.max.y)))
                            .text(r.left_center() + Vec2::new(24.0, 0.0), Align2::LEFT_CENTER, &p.name, if on { fb(14.0) } else { fp(14.0) }, TXT);
                        let resp = resp.on_hover_text(if p.client.is_empty() { p.name.clone() } else { format!("{}\n{}", p.name, p.client) });
                        if resp.clicked() { self.acts.push(Act::GoProject(p.id)); }
                        if self.item_drag().is_some() && !on {
                            self.drops.push((r, DropT::Proj(p.id)));
                            let hov = ui.ctx().pointer_latest_pos().is_some_and(|q| r.contains(q));
                            pa.rect_stroke(r, 6.0, Stroke::new(if hov { 2.5 } else { 1.0 }, PRI), StrokeKind::Inside);
                        }
                    }
                });
            });
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(246, 247, 249)).inner_margin(14.0)).show_inside(root, |ui| {
            match self.tab {
                Tab::Week => self.week_view(ui),
                Tab::Calendar => self.cal_view(ui),
                Tab::Overview => self.overview(ui),
                Tab::Projects => self.projects(ctx, ui),
                Tab::People => self.people(ui),
            }
        });
        if let Some(id) = self.drag.as_ref().filter(|d| d.k == DK::Proj).map(|d| d.id) {
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            if let Some(pos) = ctx.pointer_latest_pos() {
                let name = self.d.prname(id);
                let lp = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("projghost")));
                let g = lp.layout_no_wrap(name, fp(13.5), Color32::WHITE);
                let gr = Rect::from_min_size(pos + Vec2::new(12.0, 8.0), g.size() + Vec2::new(16.0, 10.0));
                lp.rect_filled(gr, 5.0, PRI);
                lp.galley(gr.min + Vec2::new(8.0, 5.0), g, Color32::WHITE);
            }
            if ctx.input(|i| !i.pointer.any_down()) {
                let pos = ctx.pointer_latest_pos().unwrap_or_default();
                if let Some((_, t)) = self.drops.iter().find(|(r, _)| r.contains(pos)).copied() {
                    if let Some(from) = self.d.projects.iter().position(|p| p.id == id) {
                        let pr = self.d.projects.remove(from);
                        let (tid, after) = match t { DropT::ProjBefore(x) => (x, false), DropT::ProjAfter(x) => (x, true), _ => (0, false) };
                        let at = self.d.projects.iter().position(|p| p.id == tid).map(|i| if after { i + 1 } else { i }).unwrap_or(from);
                        self.d.projects.insert(at.min(self.d.projects.len()), pr);
                        self.dirty = true;
                    }
                }
                self.drag = None;
            }
        }
        if let Some(id) = self.item_drag() {
            let pos = ctx.pointer_latest_pos().unwrap_or_default();
            let title = self.d.projects.iter().flat_map(|p| &p.sections).flat_map(|s| &s.items).find(|i| i.id == id).map(|i| i.title.clone()).unwrap_or_default();
            let lp = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("itemghost")));
            let g = lp.layout_no_wrap(title, fp(13.5), Color32::WHITE);
            let gr = Rect::from_min_size(pos + Vec2::new(12.0, 8.0), g.size() + Vec2::new(16.0, 10.0));
            lp.rect_filled(gr, 5.0, PRI);
            lp.galley(gr.min + Vec2::new(8.0, 5.0), g, Color32::WHITE);
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            if ctx.input(|i| !i.pointer.any_down()) {
                if let Some((_, t)) = self.drops.iter().find(|(r, _)| r.contains(pos)) {
                    self.acts.push(Act::MoveItem { id, to: *t });
                }
                self.drag = None;
            }
        }
        self.drops.clear();
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let r = ctx.content_rect();
            let lp = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::new("dropov")));
            lp.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(26, 115, 232, 40));
            lp.rect_stroke(r.shrink(8.0), 10.0, Stroke::new(3.0, PRI), StrokeKind::Inside);
            let txt = if self.edit.is_some() { "Thả file để đính kèm vào kết quả công việc" } else { "Thả file để tải lên hạng mục đang mở" };
            lp.text(r.center(), Align2::CENTER_CENTER, txt, fb(22.0), PRI);
        }
        // thông báo nổi ở cuối màn hình
        if let Some((m, until)) = self.msg.clone() {
            if self.now < until {
                egui::Area::new(Id::new("toast")).order(egui::Order::Tooltip).anchor(Align2::CENTER_BOTTOM, [0.0, -24.0]).interactable(false).show(ctx, |ui| {
                    egui::Frame::new().fill(Color32::from_rgb(50, 50, 50)).corner_radius(8.0).inner_margin(egui::Margin::symmetric(16, 10)).show(ui, |ui| {
                        ui.label(egui::RichText::new(m).color(Color32::WHITE).size(14.5));
                    });
                });
                ctx.request_repaint_after(std::time::Duration::from_millis(300));
            }
        }
        if self.edit.is_some() {
            self.acts.clear();
        }
        self.apply();
        self.editor(ctx);
        if self.dirty {
            self.dirty = false;
            // ghi lịch sử để Hoàn tác
            let before = std::mem::replace(&mut self.snap, self.d.clone());
            self.undo.push(before);
            if self.undo.len() > 200 { self.undo.remove(0); }
            self.redo.clear();
            if let Err(e) = model::save(&self.d) {
                self.toast(ctx, format!("LỖI LƯU DỮ LIỆU: {e}"));
            }
        }
    }
}

fn log(msg: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(model::data_dir().join("nhat_ky_loi.txt")) {
        let _ = writeln!(f, "[{}] {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), msg);
    }
}

fn main() -> eframe::Result {
    std::panic::set_hook(Box::new(|info| {
        let bt = std::backtrace::Backtrace::force_capture();
        log(&format!("PANIC: {info}\n{bt}"));
        rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Quản lý công việc - lỗi")
            .set_description(format!("Ứng dụng gặp lỗi:\n{info}\n\nChi tiết lưu trong nhat_ky_loi.txt")).show();
    }));
    log("Khởi động");
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--xuat" {
        let d = model::load();
        if !model::data_file().exists() { let _ = model::save(&d); }
        let dir = std::path::PathBuf::from(&args[2]);
        let _ = export::excel(&d, &dir.join("BaoCao.xlsx"));
        let _ = export::pdf(&d, monday(today()), &dir.join("BaoCao.pdf"));
        if let Err(e) = export::checklist_excel(&d, &dir.join("Checklist.xlsx")) { eprintln!("{e}"); }
        if let Err(e) = export::checklist_pdf(&d, &dir.join("Checklist.pdf")) { eprintln!("{e}"); }
        for p in d.projects.iter().filter(|p| !p.reports.is_empty()) {
            if let Err(e) = export::site_excel(p, &dir.join(format!("NhatKy_{}.xlsx", project_code(&p.name)))) { eprintln!("{e}"); }
        }
        return Ok(());
    }
    let icon = {
        let img = image::load_from_memory(include_bytes!("../assets/icon128.png")).unwrap().to_rgba8();
        egui::IconData { width: img.width(), height: img.height(), rgba: img.into_raw() }
    };
    log("Mở cửa sổ (OpenGL)");
    let opts = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default().with_title("Quản lý công việc").with_inner_size([1440.0, 880.0]).with_min_inner_size([1000.0, 600.0]).with_maximized(true).with_icon(icon),
        ..Default::default()
    };
    let r = eframe::run_native("Quản lý công việc", opts, Box::new(|cc| Ok(Box::new(App::new(cc)))));
    if let Err(e) = &r {
        log(&format!("run_native lỗi: {e:?}"));
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Quản lý công việc - lỗi khởi động")
            .set_description(format!("Không mở được cửa sổ ứng dụng:\n{e}\n\nHãy cập nhật driver card màn hình rồi thử lại."))
            .show();
    }
    r
}
