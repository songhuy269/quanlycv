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
