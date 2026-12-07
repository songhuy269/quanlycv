use crate::model::*;
use chrono::Duration;
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook};
use std::path::Path;

fn ftxt(f: &[Field]) -> String {
    f.iter().filter(|f| !f.k.is_empty() || !f.v.is_empty()).map(|f| format!("{}: {}", f.k, f.v)).collect::<Vec<_>>().join("\n")
}
fn rgb(c: Rgb) -> u32 {
    ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32
}

pub fn excel(d: &Data, path: &Path) -> Result<(), String> {
    let r = || -> Result<(), rust_xlsxwriter::XlsxError> {
        let mut wb = Workbook::new();
        let head = Format::new().set_bold().set_background_color(Color::RGB(0x1F4E79)).set_font_color(Color::White)
            .set_border(FormatBorder::Thin).set_align(FormatAlign::Center).set_text_wrap();
        let cell = Format::new().set_border(FormatBorder::Thin).set_text_wrap().set_align(FormatAlign::Top);
        let title = Format::new().set_bold().set_font_size(14);

        let ws = wb.add_worksheet().set_name("Tong quan du an")?;
        ws.write_with_format(0, 0, "TỔNG QUAN DỰ ÁN", &title)?;
        let h = ["Dự án", "Hạng mục", "Đầu việc", "Phụ trách", "Bắt đầu", "Kết thúc", "Trạng thái", "Tiến độ %", "Thông tin thêm", "Ghi chú"];
        for (i, (t, w)) in h.iter().zip([22, 22, 32, 16, 12, 12, 13, 10, 32, 30]).enumerate() {
            ws.write_with_format(2, i as u16, *t, &head)?;
            ws.set_column_width(i as u16, w)?;
        }
        let mut r = 3u32;
        for p in &d.projects {
            for s in p.sections.iter().filter(|s| s.kind == Kind::List) {
                for i in &s.items {
                    let v = [p.name.clone(), s.title.clone(), i.title.clone(), d.names(&i.assignees), dmo(i.start), dmo(i.end), i.status.vn().into()];
                    for (c, t) in v.iter().enumerate() {
                        ws.write_with_format(r, c as u16, t, &cell)?;
                    }
                    ws.write_with_format(r, 7, i.pct() as f64, &cell)?;
                    ws.write_with_format(r, 8, ftxt(&i.fields), &cell)?;
                    ws.write_with_format(r, 9, &i.note, &cell)?;
                    r += 1;
                }
            }
        }
        ws.autofilter(2, 0, r.max(3) - 1, 9)?;
        ws.set_freeze_panes(3, 0)?;

        let ws = wb.add_worksheet().set_name("Mau vat lieu - mau")?;
        ws.write_with_format(0, 0, "MẪU VẬT LIỆU / MẪU TRÌNH MÀU", &title)?;
        let h = ["Dự án", "Nhóm", "Tên mẫu", "Mã (RAL/...)", "Màu", "Vị trí sử dụng", "Trạng thái", "Thông tin thêm", "Ghi chú"];
        for (i, (t, w)) in h.iter().zip([22, 20, 24, 14, 10, 24, 13, 30, 30]).enumerate() {
            ws.write_with_format(2, i as u16, *t, &head)?;
            ws.set_column_width(i as u16, w)?;
        }
        let mut r = 3u32;
        for p in &d.projects {
            for s in p.sections.iter().filter(|s| s.kind == Kind::Swatch) {
                for i in &s.items {
                    for (c, t) in [&p.name, &s.title, &i.title, &i.code].iter().enumerate() {
                        ws.write_with_format(r, c as u16, *t, &cell)?;
                    }
                    let col = i.color.unwrap_or([255, 255, 255]);
                    ws.write_with_format(r, 4, "", &cell.clone().set_background_color(Color::RGB(rgb(col))))?;
                    ws.write_with_format(r, 5, &i.location, &cell)?;
                    ws.write_with_format(r, 6, i.status.vn(), &cell)?;
                    ws.write_with_format(r, 7, ftxt(&i.fields), &cell)?;
                    ws.write_with_format(r, 8, &i.note, &cell)?;
                    ws.set_row_height(r, 28)?;
                    r += 1;
                }
            }
        }

        let ws = wb.add_worksheet().set_name("Cong viec nhan su")?;
        ws.write_with_format(0, 0, "CÔNG VIỆC NHÂN SỰ", &title)?;
        let h = ["Ngày", "Nhân sự", "Công việc", "Dự án", "Giờ bắt đầu", "Số giờ", "Trạng thái", "Thông tin thêm", "Ghi chú"];
        for (i, (t, w)) in h.iter().zip([12, 18, 34, 22, 11, 8, 13, 30, 30]).enumerate() {
            ws.write_with_format(2, i as u16, *t, &head)?;
            ws.set_column_width(i as u16, w)?;
        }
        let mut ts: Vec<&Task> = d.tasks.iter().collect();
        ts.sort_by_key(|t| (t.date, d.pname(t.person), t.start_min));
        let mut r = 3u32;
        for t in ts {
            let v = [t.date.format("%d/%m/%Y").to_string(), d.pname(t.person), t.title.clone(), d.prname(t.project),
                t.start_min.map(hm).unwrap_or_default()];
            for (c, x) in v.iter().enumerate() {
                ws.write_with_format(r, c as u16, x, &cell)?;
            }
            ws.write_with_format(r, 5, t.hours as f64, &cell)?;
            ws.write_with_format(r, 6, t.status.vn(), &cell)?;
            ws.write_with_format(r, 7, ftxt(&t.fields), &cell)?;
            ws.write_with_format(r, 8, &t.note, &cell)?;
            r += 1;
        }
        ws.autofilter(2, 0, r.max(3) - 1, 8)?;
        ws.set_freeze_panes(3, 0)?;
        wb.save(path)?;
        Ok(())
    };
    r().map_err(|e| e.to_string())
}

// ===================== PDF =====================
use printpdf::{Mm, PdfDocument, PdfDocumentReference, IndirectFontRef, PdfLayerReference, Point, Polygon, path};

struct Pdf {
    doc: PdfDocumentReference,
    font: IndirectFontRef,
    bold: IndirectFontRef,
    layer: PdfLayerReference,
    y: f32, // mm từ trên xuống
}
const PW: f32 = 297.0;
const PH: f32 = 210.0;
const M: f32 = 12.0;

impl Pdf {
    fn new_page(&mut self) {
        let (p, l) = self.doc.add_page(Mm(PW), Mm(PH), "L");
        self.layer = self.doc.get_page(p).get_layer(l);
        self.y = M;
    }
    fn need(&mut self, h: f32) {
        if self.y + h > PH - M {
            self.new_page();
        }
    }
    fn text(&self, s: &str, size: f32, x: f32, y: f32, bold: bool) {
        self.layer.use_text(s, size, Mm(x), Mm(PH - y), if bold { &self.bold } else { &self.font });
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, fill: Option<Rgb>) {
        let pts = vec![
            (Point::new(Mm(x), Mm(PH - y)), false),
            (Point::new(Mm(x + w), Mm(PH - y)), false),
            (Point::new(Mm(x + w), Mm(PH - y - h)), false),
            (Point::new(Mm(x), Mm(PH - y - h)), false),
        ];
        let c = |c: Rgb| printpdf::Color::Rgb(printpdf::Rgb::new(c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, None));
        self.layer.set_outline_color(c([120, 120, 120]));
        self.layer.set_outline_thickness(0.3);
        let mode = if let Some(f) = fill {
            self.layer.set_fill_color(c(f));
            path::PaintMode::FillStroke
        } else {
            path::PaintMode::Stroke
        };
        self.layer.add_polygon(Polygon { rings: vec![pts], mode, winding_order: path::WindingOrder::NonZero });
        self.layer.set_fill_color(c([0, 0, 0]));
    }
    fn h1(&mut self, s: &str, size: f32) {
        self.need(12.0);
        self.y += size * 0.45;
        self.text(s, size, M, self.y, true);
        self.y += 3.0;
    }
    // bảng: cột (tiêu đề, độ rộng mm); hàng: chuỗi + ô màu tùy chọn
    fn table(&mut self, cols: &[(&str, f32)], rows: &[(Vec<String>, Option<(usize, Rgb)>)]) {
        let fs = 8.0;
        let cw = |w: f32| ((w - 2.0) / (fs * 0.19)).max(1.0) as usize; // số ký tự / dòng (ước lượng)
        let wrap = |s: &str, n: usize| -> Vec<String> {
            let mut out = vec![];
            for para in s.split('\n') {
                let mut line = String::new();
                for w in para.split(' ') {
                    if line.chars().count() + w.chars().count() + 1 > n && !line.is_empty() {
                        out.push(std::mem::take(&mut line));
                    }
                    if !line.is_empty() { line.push(' '); }
                    line.push_str(w);
                }
                out.push(line);
            }
            out
        };
        let header = |p: &mut Pdf| {
            let mut x = M;
            for (t, w) in cols {
                p.rect(x, p.y, *w, 6.0, Some([225, 230, 238]));
                p.text(t, fs, x + 1.0, p.y + 4.2, true);
                x += w;
            }
            p.y += 6.0;
        };
        self.need(14.0);
        header(self);
        for (cells, sw) in rows {
            let lines: Vec<Vec<String>> = cells.iter().zip(cols).map(|(c, (_, w))| wrap(c, cw(*w))).collect();
            let n = lines.iter().map(|l| l.len()).max().unwrap_or(1).max(1);
            let h = n as f32 * 3.6 + 2.4;
            if self.y + h > PH - M {
                self.new_page();
                header(self);
            }
            let mut x = M;
            for (ci, (_, w)) in cols.iter().enumerate() {
                let fill = sw.filter(|(i, _)| *i == ci).map(|(_, c)| c);
                self.rect(x, self.y, *w, h, fill);
                for (li, l) in lines[ci].iter().enumerate() {
                    self.text(l, fs, x + 1.0, self.y + 3.6 + li as f32 * 3.6, false);
                }
                x += w;
            }
            self.y += h;
        }
        self.y += 4.0;
    }
}

fn font_bytes(bold: bool) -> Result<Vec<u8>, String> {
    let dirs = ["C:\\Windows\\Fonts", "/usr/share/fonts/truetype/dejavu", "/usr/share/fonts/truetype/liberation"];
    let names: &[&str] = if bold { &["arialbd.ttf", "DejaVuSans-Bold.ttf", "LiberationSans-Bold.ttf"] } else { &["arial.ttf", "DejaVuSans.ttf", "LiberationSans-Regular.ttf"] };
    for d in dirs {
        for n in names {
            if let Ok(b) = std::fs::read(Path::new(d).join(n)) {
                return Ok(b);
            }
        }
    }
    Err("Không tìm thấy font Arial trong C:\\Windows\\Fonts".into())
}

pub fn pdf(d: &Data, week: chrono::NaiveDate, path: &Path) -> Result<(), String> {
    let (doc, p, l) = PdfDocument::new("Bao cao cong viec", Mm(PW), Mm(PH), "L");
    let font = doc.add_external_font(&font_bytes(false)?[..]).map_err(|e| e.to_string())?;
    let bold = doc.add_external_font(&font_bytes(true)?[..]).map_err(|e| e.to_string())?;
    let layer = doc.get_page(p).get_layer(l);
    let mut pd = Pdf { doc, font, bold, layer, y: M };
    let td = today();
    pd.h1(&format!("BÁO CÁO CÔNG VIỆC — ngày {}", td.format("%d/%m/%Y")), 15.0);
    for p in &d.projects {
        pd.h1(&format!("Dự án: {}{}  (tiến độ {:.0}%)", p.name, if p.client.is_empty() { String::new() } else { format!(" — {}", p.client) }, p.progress()), 12.0);
        if !p.progress_note.is_empty() {
            for line in p.progress_note.lines() {
                pd.need(6.0);
                pd.y += 4.0;
                pd.text(&format!("Tiến độ: {line}"), 9.5, M, pd.y, false);
            }
            pd.y += 2.0;
        }
        for s in &p.sections {
            if s.items.is_empty() { continue; }
            pd.need(16.0);
            pd.y += 3.0;
            pd.text(&s.title, 10.0, M, pd.y, true);
            pd.y += 2.0;
            if s.kind == Kind::Swatch {
                let rows: Vec<_> = s.items.iter().map(|i| {
                    (vec![i.title.clone(), i.code.clone(), String::new(), i.location.clone(), i.status.vn().into(), ftxt(&i.fields), i.note.clone()], i.color.map(|c| (2usize, c)))
                }).collect();
                pd.table(&[("Tên mẫu", 45.0), ("Mã", 28.0), ("Màu", 18.0), ("Vị trí sử dụng", 40.0), ("Trạng thái", 22.0), ("Thông tin thêm", 60.0), ("Ghi chú", 60.0)], &rows);
            } else {
                let rows: Vec<_> = s.items.iter().enumerate().map(|(n, i)| {
                    let late = i.end.map(|e| e < td && i.status != Status::Done).unwrap_or(false);
                    (vec![(n + 1).to_string(), i.title.clone(), d.names(&i.assignees), dmo(i.start), dmo(i.end),
                        format!("{}{}", i.status.vn(), if late { " (TRỄ)" } else { "" }), format!("{:.0}", i.pct()), ftxt(&i.fields), i.note.clone()], None)
                }).collect();
                pd.table(&[("#", 8.0), ("Đầu việc", 62.0), ("Phụ trách", 28.0), ("Bắt đầu", 20.0), ("Kết thúc", 20.0), ("Trạng thái", 26.0), ("%", 10.0), ("Thông tin thêm", 50.0), ("Ghi chú", 49.0)], &rows);
            }
        }
    }
    pd.new_page();
    let we = week + Duration::days(6);
    pd.h1(&format!("Công việc nhân sự tuần {} – {}", dm(week), we.format("%d/%m/%Y")), 13.0);
    for per in &d.people {
        let mut ts: Vec<&Task> = d.tasks.iter().filter(|t| t.person == per.id && t.date >= week && t.date <= we).collect();
        if ts.is_empty() { continue; }
        ts.sort_by_key(|t| (t.date, t.start_min));
        let hrs: f32 = ts.iter().map(|t| t.hours).sum::<f32>() + 0.0;
        pd.need(16.0);
        pd.y += 3.0;
        pd.text(&format!("{} — {} giờ", per.name, hrs), 10.0, M, pd.y, true);
        pd.y += 2.0;
        let rows: Vec<_> = ts.iter().map(|t| {
            (vec![format!("{} {}", DOW[chrono::Datelike::weekday(&t.date).num_days_from_monday() as usize], dm(t.date)), t.start_min.map(hm).unwrap_or_default(),
                t.title.clone(), d.prname(t.project), format!("{}", t.hours), t.status.vn().into(), t.note.clone()], None)
        }).collect();
        pd.table(&[("Ngày", 20.0), ("Giờ", 14.0), ("Công việc", 80.0), ("Dự án", 45.0), ("Số giờ", 14.0), ("Trạng thái", 24.0), ("Ghi chú", 76.0)], &rows);
    }
    let f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    pd.doc.save(&mut std::io::BufWriter::new(f)).map_err(|e| e.to_string())
}

// ===================== Checklist mẫu (gửi mua hàng / họa sĩ) =====================
pub struct Sample<'a> {
    pub project: &'a Project,
    pub group: &'a str,
    pub item: &'a Item,
}
pub fn samples(d: &Data) -> Vec<Sample<'_>> {
    let mut v = vec![];
    for p in &d.projects {
        for s in p.sections.iter().filter(|s| s.kind == Kind::Swatch) {
            for i in &s.items {
                v.push(Sample { project: p, group: &s.title, item: i });
            }
        }
    }
    v
}
fn hex(c: Option<Rgb>) -> String {
    c.map(|c| format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])).unwrap_or_default()
}
/// Ảnh mẫu thu nhỏ dạng PNG (để nhúng vào Excel)
fn thumb_png(name: &str) -> Option<Vec<u8>> {
    if name.is_empty() {
        return None;
    }
    let img = image::open(img_dir().join(name)).ok()?.thumbnail(320, 320);
    let mut buf = std::io::Cursor::new(Vec::new());
    img.write_to(&mut buf, image::ImageFormat::Png).ok()?;
    Some(buf.into_inner())
}

pub fn checklist_excel(d: &Data, path: &Path) -> Result<(), String> {
    let r = || -> Result<(), rust_xlsxwriter::XlsxError> {
        let mut wb = Workbook::new();
        let head = Format::new().set_bold().set_background_color(Color::RGB(0x1F4E79)).set_font_color(Color::White)
            .set_border(FormatBorder::Thin).set_align(FormatAlign::Center).set_align(FormatAlign::VerticalCenter).set_text_wrap();
        let cell = Format::new().set_border(FormatBorder::Thin).set_text_wrap().set_align(FormatAlign::VerticalCenter);
        let center = cell.clone().set_align(FormatAlign::Center);
        let grp = Format::new().set_bold().set_background_color(Color::RGB(0xE8F0FE)).set_border(FormatBorder::Thin);
        let ws = wb.add_worksheet().set_name("Checklist mau")?;
        ws.write_with_format(0, 0, "CHECKLIST MẪU VẬT LIỆU / MẪU MÀU / MẪU ĐÈN", &Format::new().set_bold().set_font_size(15))?;
        ws.write(1, 0, format!("Ngày xuất: {}   —   Gửi: Bộ phận mua hàng / Họa sĩ làm mẫu", today().format("%d/%m/%Y")))?;
        let cols = [("STT", 5.0), ("Ảnh mẫu", 20.0), ("Tên mẫu", 24.0), ("Mã màu / mẫu", 16.0), ("Màu", 9.0), ("Mã HEX", 10.0),
            ("Vị trí sử dụng", 24.0), ("Thông tin thêm", 26.0), ("Ghi chú", 24.0), ("Trạng thái", 12.0),
            ("Đã mua", 8.0), ("Họa sĩ đã làm mẫu", 10.0), ("Ghi chú mua hàng / họa sĩ", 26.0)];
        for (i, (t, w)) in cols.iter().enumerate() {
            ws.write_with_format(3, i as u16, *t, &head)?;
            ws.set_column_width(i as u16, *w)?;
        }
        ws.set_row_height(3, 32)?;
        let last = cols.len() as u16 - 1;
        let mut r = 4u32;
        let mut stt = 0;
        let list = samples(d);
        let mut cur = u64::MAX;
        for s in &list {
            if s.project.id != cur {
                cur = s.project.id;
                let t = if s.project.client.is_empty() { s.project.name.clone() } else { format!("{} — {}", s.project.name, s.project.client) };
                ws.merge_range(r, 0, r, last, &t, &grp)?;
                ws.set_row_height(r, 22)?;
                r += 1;
            }
            let i = s.item;
            stt += 1;
            ws.set_row_height(r, 80)?;
            ws.write_with_format(r, 0, stt, &center)?;
            ws.write_with_format(r, 1, "", &cell)?;
            if let Some(png) = thumb_png(&i.img) {
                if let Ok(img) = rust_xlsxwriter::Image::new_from_buffer(&png) {
                    ws.insert_image_fit_to_cell(r, 1, &img, true)?;
                }
            }
            ws.write_with_format(r, 2, format!("{}\n({})", i.title, s.group), &cell)?;
            ws.write_with_format(r, 3, &i.code, &cell)?;
            match i.color {
                Some(col) => ws.write_with_format(r, 4, "", &cell.clone().set_background_color(Color::RGB(rgb(col))))?,
                None => ws.write_with_format(r, 4, "", &cell)?,
            };
            ws.write_with_format(r, 5, hex(i.color), &center)?;
            ws.write_with_format(r, 6, &i.location, &cell)?;
            ws.write_with_format(r, 7, ftxt(&i.fields), &cell)?;
            ws.write_with_format(r, 8, &i.note, &cell)?;
            ws.write_with_format(r, 9, i.status.vn(), &center)?;
            ws.write_with_format(r, 10, "", &cell)?;
            ws.write_with_format(r, 11, "", &cell)?;
            let tick = Format::new().set_border(FormatBorder::Thin).set_align(FormatAlign::Center).set_align(FormatAlign::VerticalCenter)
                .set_font_size(16).set_bold().set_font_color(Color::RGB(0x188038));
            ws.write_with_format(r, 10, "", &tick)?;
            ws.write_with_format(r, 11, if i.status == Status::Done { "✔" } else { "" }, &tick)?;
            ws.write_with_format(r, 12, "", &cell)?;
            r += 1;
        }
        if r > 4 {
            let dv = rust_xlsxwriter::DataValidation::new().allow_list_strings(&["✔", "✘"])?
                .set_input_title("Đánh dấu")?.set_input_message("Chọn ✔ khi đã xong, ✘ khi không làm")?;
            ws.add_data_validation(4, 10, r - 1, 11, &dv)?;
        }
        ws.set_freeze_panes(4, 0)?;
        ws.set_landscape();
        ws.set_paper_size(9);
        ws.set_print_fit_to_pages(1, 0);
        ws.set_repeat_rows(3, 3)?;
        wb.save(path)?;
        Ok(())
    };
    r().map_err(|e| e.to_string())
}

pub fn checklist_pdf(d: &Data, path: &Path) -> Result<(), String> {
    use printpdf::image_crate as ic;
    let (doc, p, l) = PdfDocument::new("Checklist mau", Mm(PW), Mm(PH), "L");
    let font = doc.add_external_font(&font_bytes(false)?[..]).map_err(|e| e.to_string())?;
    let bold = doc.add_external_font(&font_bytes(true)?[..]).map_err(|e| e.to_string())?;
    let layer = doc.get_page(p).get_layer(l);
    let mut pd = Pdf { doc, font, bold, layer, y: M };
    pd.h1("CHECKLIST MẪU VẬT LIỆU / MẪU MÀU / MẪU ĐÈN", 15.0);
    pd.text(&format!("Ngày xuất: {}  —  Gửi: Bộ phận mua hàng / Họa sĩ làm mẫu", today().format("%d/%m/%Y")), 9.0, M, pd.y + 3.0, false);
    pd.y += 7.0;
    // cột: STT, Ảnh, Tên, Mã, Màu, Vị trí, Thông tin, Trạng thái, Mua, Họa sĩ
    let cols: [(&str, f32); 10] = [("STT", 9.0), ("Ảnh mẫu", 34.0), ("Tên mẫu", 42.0), ("Mã màu / mẫu", 30.0), ("Màu", 18.0),
        ("Vị trí sử dụng", 38.0), ("Thông tin thêm / ghi chú", 52.0), ("Trạng thái", 18.0), ("Đã mua", 16.0), ("Họa sĩ", 16.0)];
    let rh = 26.0;
    let header = |pd: &mut Pdf| {
        let mut x = M;
        for (t, w) in cols {
            pd.rect(x, pd.y, w, 7.0, Some([225, 230, 238]));
            pd.text(t, 8.0, x + 1.2, pd.y + 4.8, true);
            x += w;
        }
        pd.y += 7.0;
    };
    header(&mut pd);
    let wrap = |s: &str, w: f32| -> Vec<String> {
        let n = ((w - 2.0) / (8.0 * 0.19)) as usize;
        let mut out = vec![];
        for para in s.split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                if line.chars().count() + word.chars().count() + 1 > n && !line.is_empty() {
                    out.push(std::mem::take(&mut line));
                }
                if !line.is_empty() { line.push(' '); }
                line.push_str(word);
            }
            out.push(line);
        }
        out
    };
    let mut cur = u64::MAX;
    for (k, s) in samples(d).iter().enumerate() {
        let i = s.item;
        if s.project.id != cur {
            cur = s.project.id;
            if pd.y + 8.0 + rh > PH - M { pd.new_page(); header(&mut pd); }
            let tw: f32 = cols.iter().map(|c| c.1).sum();
            pd.rect(M, pd.y, tw, 7.0, Some([232, 240, 254]));
            let t = if s.project.client.is_empty() { s.project.name.clone() } else { format!("{} — {}", s.project.name, s.project.client) };
            pd.text(&t, 9.0, M + 1.5, pd.y + 4.9, true);
            pd.y += 7.0;
        }
        if pd.y + rh > PH - M { pd.new_page(); header(&mut pd); }
        let y = pd.y;
        let mut x = M;
        let info = [ftxt(&i.fields), i.note.clone()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
        let texts: [String; 10] = [(k + 1).to_string(), String::new(), format!("{}\n({})", i.title, s.group), i.code.clone(), hex(i.color),
            i.location.clone(), info, i.status.vn().into(), String::new(), String::new()];
        for (ci, (_, w)) in cols.iter().enumerate() {
            pd.rect(x, y, *w, rh, None);
            if ci == 4 {
                if let Some(col) = i.color {
                    pd.rect(x + 2.0, y + 2.0, w - 4.0, 13.0, Some(col));
                }
                pd.text(&texts[ci], 7.0, x + 1.5, y + 20.0, false);
            } else if ci == 8 || ci == 9 {
                let done = ci == 9 && i.status == Status::Done;
                pd.rect(x + w / 2.0 - 2.5, y + rh / 2.0 - 2.5, 5.0, 5.0, None);
                if done { pd.text("x", 9.0, x + w / 2.0 - 1.3, y + rh / 2.0 + 1.6, true); }
            } else if ci == 1 {
                if !i.img.is_empty() {
                    if let Ok(img) = ic::open(img_dir().join(&i.img)) {
                        let img = ic::DynamicImage::ImageRgb8(img.thumbnail(400, 400).to_rgb8());
                        let (iw, ih) = (img.width() as f32, img.height() as f32);
                        let (bw, bh) = (w - 2.0, rh - 2.0);
                        let k = (bw / iw).min(bh / ih); // mm / px
                        let dpi = 25.4 / k;
                        let (dw, dh) = (iw * k, ih * k);
                        printpdf::Image::from_dynamic_image(&img).add_to_layer(pd.layer.clone(), printpdf::ImageTransform {
                            translate_x: Some(Mm(x + 1.0 + (bw - dw) / 2.0)),
                            translate_y: Some(Mm(PH - (y + 1.0 + (bh - dh) / 2.0) - dh)),
                            dpi: Some(dpi),
                            ..Default::default()
                        });
                    }
                }
            } else {
                for (li, line) in wrap(&texts[ci], *w).iter().take(6).enumerate() {
                    pd.text(line, 8.0, x + 1.2, y + 4.0 + li as f32 * 3.6, ci == 2 && li == 0);
                }
            }
            x += w;
        }
        pd.y += rh;
    }
    let f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    pd.doc.save(&mut std::io::BufWriter::new(f)).map_err(|e| e.to_string())
}

// ===================== Nhật ký hiện trường =====================
pub fn site_excel(p: &Project, path: &Path) -> Result<(), String> {
    use crate::site;
    let r = || -> Result<(), rust_xlsxwriter::XlsxError> {
        let mut wb = Workbook::new();
        let head = Format::new().set_bold().set_background_color(Color::RGB(0x1F4E79)).set_font_color(Color::White)
            .set_border(FormatBorder::Thin).set_align(FormatAlign::Center).set_text_wrap();
        let cell = Format::new().set_border(FormatBorder::Thin).set_text_wrap().set_align(FormatAlign::Top);
        let title = Format::new().set_bold().set_font_size(14);
        let mut rs: Vec<&site::Report> = p.reports.iter().filter(|r| r.date.is_some()).collect();
        rs.sort_by_key(|r| r.date);
        // 1. Nhật ký theo ngày
        let ws = wb.add_worksheet().set_name("Nhat ky theo ngay")?;
        ws.write_with_format(0, 0, format!("NHẬT KÝ HIỆN TRƯỜNG — {}", p.name), &title)?;
        let h = [("Ngày", 11), ("Thời gian", 14), ("Thời tiết", 18), ("Nhân lực", 26), ("Tổng NL", 8), ("Thiết bị", 26), ("Tổng TB", 8),
            ("Công việc / lũy kế", 50), ("Tổng kết", 30), ("Kế hoạch", 30), ("Vướng mắc / hỏng hóc", 30), ("An toàn", 24)];
        for (i, (t, w)) in h.iter().enumerate() {
            ws.write_with_format(2, i as u16, *t, &head)?;
            ws.set_column_width(i as u16, *w)?;
        }
        let fmt = |v: &[site::Count]| v.iter().map(|c| format!("{}{}: {}", if c.sub { "  → " } else { "" }, c.name, c.qty)).collect::<Vec<_>>().join("\n");
        for (k, r) in rs.iter().enumerate() {
            let row = 3 + k as u32;
            let works = r.works.iter().map(|w| {
                let lk = match (w.done, w.total) { (Some(a), Some(b)) => format!(": lũy kế {a}/{b}"), (Some(a), None) => format!(": lũy kế {a}"), _ => String::new() };
                format!("- {}{}{}", w.desc, lk, w.pct.map(|p| format!(" ({p:.0}%)")).unwrap_or_default())
            }).collect::<Vec<_>>().join("\n");
            let vals = [r.date.unwrap().format("%d/%m/%Y").to_string(), r.time.clone(), r.weather.clone(), fmt(&r.labor)];
            for (c, v) in vals.iter().enumerate() { ws.write_with_format(row, c as u16, v, &cell)?; }
            ws.write_with_format(row, 4, r.labor_total() as f64, &cell)?;
            ws.write_with_format(row, 5, fmt(&r.equip), &cell)?;
            ws.write_with_format(row, 6, r.equip_total() as f64, &cell)?;
            for (c, v) in [works, r.summary.clone(), r.plan.clone(), r.all_issues(), r.safety.clone()].iter().enumerate() {
                ws.write_with_format(row, 7 + c as u16, v, &cell)?;
            }
        }
        ws.set_freeze_panes(3, 1)?;
        // 2. Nhân lực & thiết bị theo ngày (ma trận)
        for (sheet, get) in [("Nhan luc theo ngay", 0), ("Thiet bi theo ngay", 1)] {
            let ws = wb.add_worksheet().set_name(sheet)?;
            let mut names: Vec<String> = vec![];
            for r in &rs {
                for c in if get == 0 { &r.labor } else { &r.equip } {
                    if !c.sub && !names.contains(&c.name) { names.push(c.name.clone()); }
                }
            }
            ws.write_with_format(0, 0, "Ngày", &head)?;
            ws.set_column_width(0, 12)?;
            for (i, n) in names.iter().enumerate() {
                ws.write_with_format(0, 1 + i as u16, n, &head)?;
                ws.set_column_width(1 + i as u16, 12)?;
            }
            let tc = 1 + names.len() as u16;
            ws.write_with_format(0, tc, "Tổng", &head)?;
            for (k, r) in rs.iter().enumerate() {
                let row = 1 + k as u32;
                ws.write_with_format(row, 0, r.date.unwrap().format("%d/%m/%Y").to_string(), &cell)?;
                let v = if get == 0 { &r.labor } else { &r.equip };
                for (i, n) in names.iter().enumerate() {
                    let q: f32 = v.iter().filter(|c| !c.sub && &c.name == n).map(|c| c.qty).sum();
                    if q > 0.0 { ws.write_with_format(row, 1 + i as u16, q as f64, &cell)?; } else { ws.write_with_format(row, 1 + i as u16, "", &cell)?; }
                }
                ws.write_with_format(row, tc, if get == 0 { r.labor_total() } else { r.equip_total() } as f64, &cell)?;
            }
            let last = rs.len() as u32;
            if last > 0 {
                let bold = cell.clone().set_bold();
                ws.write_with_format(last + 1, 0, "Cộng", &bold)?;
                for c in 1..=tc {
                    let col = rust_xlsxwriter::utility::column_number_to_name(c);
                    ws.write_formula_with_format(last + 1, c, format!("=SUM({col}2:{col}{})", last + 1).as_str(), &bold)?;
                }
            }
            ws.set_freeze_panes(1, 1)?;
        }
        // 3. Lũy kế công việc (mới nhất)
        let ws = wb.add_worksheet().set_name("Luy ke cong viec")?;
        let agg = site::aggregate(&p.reports, chrono::NaiveDate::MIN, chrono::NaiveDate::MAX);
        for (i, (t, w)) in [("Công việc", 50), ("Lũy kế", 10), ("Tổng", 10), ("Đạt %", 10), ("Cập nhật", 12)].iter().enumerate() {
            ws.write_with_format(0, i as u16, *t, &head)?;
            ws.set_column_width(i as u16, *w)?;
        }
        for (k, w) in agg.works.iter().enumerate() {
            let row = 1 + k as u32;
            ws.write_with_format(row, 0, &w.desc, &cell)?;
            match w.done { Some(x) => ws.write_with_format(row, 1, x as f64, &cell)?, None => ws.write_with_format(row, 1, "", &cell)? };
            match w.total { Some(x) => ws.write_with_format(row, 2, x as f64, &cell)?, None => ws.write_with_format(row, 2, "", &cell)? };
            match w.pct { Some(x) => ws.write_with_format(row, 3, (x as f64 * 10.0).round() / 10.0, &cell)?, None => ws.write_with_format(row, 3, "", &cell)? };
            ws.write_with_format(row, 4, w.last.format("%d/%m/%Y").to_string(), &cell)?;
        }
        wb.save(path)?;
        Ok(())
    };
    r().map_err(|e| e.to_string())
}
