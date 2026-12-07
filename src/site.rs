// Nhật ký hiện trường: đọc báo cáo dán từ Zalo/Teams và tổng hợp theo ngày / tuần / tháng
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Count {
    pub name: String,
    pub qty: f32,
    pub sub: bool, // dòng chi tiết (→ Lắp đặt: 7) – không cộng vào tổng
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Work {
    pub desc: String,          // nội dung công việc (đã bỏ phần lũy kế)
    pub done: Option<f32>,     // lũy kế đã làm
    pub total: Option<f32>,    // tổng khối lượng
    pub pct: Option<f32>,      // % đạt
    pub raw: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Report {
    pub id: u64,
    pub date: Option<NaiveDate>,
    pub raw: String,          // nội dung dán vào (gốc)
    pub issues: String,       // vướng mắc / khó khăn / hỏng hóc (ghi thêm tay)
    pub imgs: Vec<String>,    // ảnh hiện trường (trong thư mục dự án/Nhat ky hien truong)
    // phần đọc tự động từ raw
    pub reporter: String,
    pub time: String,
    pub weather: String,
    pub labor: Vec<Count>,
    pub equip: Vec<Count>,
    pub safety: String,
    pub works: Vec<Work>,
    pub summary: String,      // dòng *** tổng kết
    pub plan: String,         // kế hoạch ngày sau
    pub issues_auto: String,  // vướng mắc đọc được trong báo cáo
}

impl Report {
    pub fn labor_total(&self) -> f32 {
        self.labor.iter().filter(|c| !c.sub).map(|c| c.qty).sum::<f32>() + 0.0
    }
    pub fn equip_total(&self) -> f32 {
        self.equip.iter().filter(|c| !c.sub).map(|c| c.qty).sum::<f32>() + 0.0
    }
    pub fn all_issues(&self) -> String {
        [self.issues_auto.trim(), self.issues.trim()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("\n")
    }
}

fn fold(s: &str) -> String {
    const SRC: &str = "àáạảãâầấậẩẫăằắặẳẵèéẹẻẽêềếệểễìíịỉĩòóọỏõôồốộổỗơờớợởỡùúụủũưừứựửữỳýỵỷỹđ";
    const DST: &str = "aaaaaaaaaaaaaaaaaeeeeeeeeeeeiiiiiooooooooooooooooouuuuuuuuuuuyyyyyd";
    s.to_lowercase().chars().map(|c| SRC.chars().position(|x| x == c).and_then(|i| DST.chars().nth(i)).unwrap_or(c)).collect()
}

/// Lấy số đầu tiên trong chuỗi (hỗ trợ 01, 7người, 2,5)
fn first_num(s: &str) -> Option<f32> {
    let mut buf = String::new();
    let mut started = false;
    for ch in s.chars() {
        if ch.is_ascii_digit() || (started && (ch == '.' || ch == ',')) {
            started = true;
            buf.push(if ch == ',' { '.' } else { ch });
        } else if started {
            break;
        }
    }
    buf.trim_end_matches('.').parse().ok()
}

/// Ngày trong câu "Ngày 7/12/2026", "ngày 07-12", "7.12.2026"
pub fn find_date(text: &str, default_year: i32) -> Option<NaiveDate> {
    let f = fold(text);
    let idx = f.find("ngay").map(|i| i + 4).unwrap_or(0);
    for start in [idx, 0] {
        let tail: Vec<char> = f[start..].chars().collect();
        let mut i = 0;
        while i < tail.len() {
            if tail[i].is_ascii_digit() {
                let mut parts: Vec<String> = vec![String::new()];
                let mut j = i;
                while j < tail.len() && parts.len() <= 3 {
                    let c = tail[j];
                    if c.is_ascii_digit() {
                        parts.last_mut().unwrap().push(c);
                    } else if (c == '/' || c == '-' || c == '.') && !parts.last().unwrap().is_empty() && j + 1 < tail.len() && tail[j + 1].is_ascii_digit() {
                        parts.push(String::new());
                    } else {
                        break;
                    }
                    j += 1;
                }
                if parts.len() >= 2 {
                    let d: u32 = parts[0].parse().unwrap_or(0);
                    let m: u32 = parts[1].parse().unwrap_or(0);
                    let mut y: i32 = parts.get(2).and_then(|y| y.parse().ok()).unwrap_or(default_year);
                    if y < 100 {
                        y += 2000;
                    }
                    if let Some(dt) = NaiveDate::from_ymd_opt(y, m, d) {
                        return Some(dt);
                    }
                }
                i = j.max(i + 1);
            } else {
                i += 1;
            }
        }
    }
    None
}

#[derive(PartialEq, Clone, Copy)]
enum Sec {
    None,
    Labor,
    Equip,
    Safety,
    Work,
    Plan,
    Issue,
}

fn header_kind(f: &str) -> Option<Sec> {
    // f: dòng đã bỏ dấu, chữ thường, đã bỏ số thứ tự đầu dòng
    let t = f.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ')' || c == ':' || c == ' ' || c == '/');
    let starts = |k: &str| t.starts_with(k);
    if starts("nhan luc") || starts("nhan su") || starts("lao dong") {
        return Some(Sec::Labor);
    }
    if starts("thiet bi") || starts("may moc") || starts("xe may") {
        return Some(Sec::Equip);
    }
    if starts("cong tac an toan") || starts("an toan") || starts("atld") {
        return Some(Sec::Safety);
    }
    if starts("cong viec") || starts("khoi luong") || starts("noi dung cong viec") || starts("ket qua") {
        return Some(Sec::Work);
    }
    if t.contains("ke hoach") {
        return Some(Sec::Plan);
    }
    if starts("vuong mac") || starts("kho khan") || starts("ton tai") || starts("kien nghi") || starts("su co") || starts("hong hoc") || starts("de xuat") {
        return Some(Sec::Issue);
    }
    None
}

fn is_numbered_header(line: &str) -> bool {
    let t = line.trim();
    let mut chars = t.chars();
    let first = chars.next();
    matches!(first, Some(c) if c.is_ascii_digit()) && t.chars().take(4).any(|c| c == ':' || c == '.' || c == ')' || c == '/')
}

fn clean_bullet(s: &str) -> String {
    s.trim().trim_start_matches(|c: char| "-–—•*+>→ ".contains(c)).trim().to_string()
}

fn parse_count(line: &str, sub: bool) -> Option<Count> {
    let t = clean_bullet(line);
    let (name, rest) = match t.split_once(':') {
        Some((a, b)) => (a.trim().to_string(), b.to_string()),
        None => {
            // "Xe bum 02"
            let pos = t.find(|c: char| c.is_ascii_digit())?;
            (t[..pos].trim().to_string(), t[pos..].to_string())
        }
    };
    let qty = first_num(&rest)?;
    if name.is_empty() {
        return None;
    }
    Some(Count { name: normalize_name(&name), qty, sub })
}

fn normalize_name(s: &str) -> String {
    let s = s.trim().trim_end_matches(|c: char| c == '-' || c == ':' || c == ' ');
    let mut out = String::new();
    for (i, w) in s.split_whitespace().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(w);
    }
    // viết hoa chữ đầu để gộp "xe cẩu" và "Xe cẩu"
    let mut cs = out.chars();
    match cs.next() {
        Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
        None => out,
    }
}

fn parse_work(line: &str) -> Work {
    let t = clean_bullet(line);
    let f = fold(&t);
    let mut w = Work { raw: t.clone(), ..Default::default() };
    // lũy kế a / b
    let key = ["luy ke", "lui ke", "luyke"].iter().find_map(|k| f.find(k).map(|i| (i, k.len())));
    let mut cut = t.len();
    if let Some((i, klen)) = key {
        // vị trí trong chuỗi gốc: đếm ký tự tương ứng
        let ci = f[..i].chars().count();
        let byte_i = t.char_indices().nth(ci).map(|(b, _)| b).unwrap_or(t.len());
        cut = cut.min(byte_i);
        let after: String = f[i + klen..].to_string();
        if let Some(a) = first_num(&after) {
            w.done = Some(a);
            if let Some(slash) = after.find('/') {
                w.total = first_num(&after[slash + 1..]);
            }
        }
    }
    if let Some(i) = f.rfind("dat ") {
        if let Some(p) = first_num(&f[i + 4..]) {
            if f[i..].contains('%') {
                w.pct = Some(p);
                let ci = f[..i].chars().count();
                let byte_i = t.char_indices().nth(ci).map(|(b, _)| b).unwrap_or(t.len());
                cut = cut.min(byte_i);
            }
        }
    }
    if w.pct.is_none() {
        if let (Some(a), Some(b)) = (w.done, w.total) {
            if b > 0.0 {
                w.pct = Some(a / b * 100.0);
            }
        }
    }
    w.desc = t[..cut].trim().trim_end_matches(|c: char| c == ':' || c == ',' || c == '-' || c == ' ').trim().to_string();
    if w.desc.is_empty() {
        w.desc = t;
    }
    w
}

/// Đọc nội dung báo cáo; giữ nguyên id, raw, issues, imgs của r.
pub fn parse_into(r: &mut Report, default_year: i32) {
    let text = r.raw.replace('\r', "");
    r.labor.clear();
    r.equip.clear();
    r.works.clear();
    r.safety.clear();
    r.summary.clear();
    r.plan.clear();
    r.issues_auto.clear();
    r.time.clear();
    r.weather.clear();
    r.reporter.clear();
    if r.date.is_none() {
        r.date = find_date(&text, default_year);
    }
    let mut sec = Sec::None;
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        let f = fold(l);
        let fb = fold(&clean_bullet(l));
        if fb.starts_with("thoi gian") {
            r.time = l.split_once(':').map(|x| x.1.trim().to_string()).unwrap_or_default();
            continue;
        }
        if fb.starts_with("thoi tiet") {
            r.weather = l.split_once(':').map(|x| x.1.trim().to_string()).unwrap_or_default();
            continue;
        }
        if f.starts_with("bao cao") && r.reporter.is_empty() && sec == Sec::None {
            continue;
        }
        if l.starts_with("***") || l.starts_with("**") {
            let t = l.trim_start_matches('*').trim();
            if fold(t).contains("ke hoach") {
                sec = Sec::Plan;
                r.plan.push_str(t);
                r.plan.push('\n');
            } else {
                r.summary.push_str(t);
                r.summary.push('\n');
            }
            continue;
        }
        // tiêu đề mục
        if let Some(k) = header_kind(&fb) {
            let numbered = is_numbered_header(l);
            let body = clean_bullet(l).trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ')' || c == ':' || c == '/' || c == ' ').to_string();
            let rest = body.split_once(':').map(|x| x.1.trim().to_string()).unwrap_or_default();
            if numbered || rest.is_empty() || matches!(k, Sec::Safety | Sec::Plan | Sec::Issue) {
                sec = k;
                if !rest.is_empty() {
                    match k {
                        Sec::Safety => r.safety.push_str(&rest),
                        Sec::Plan => { r.plan.push_str(&clean_bullet(l)); r.plan.push('\n'); }
                        Sec::Issue => { r.issues_auto.push_str(&rest); r.issues_auto.push('\n'); }
                        Sec::Work => r.works.push(parse_work(&rest)),
                        _ => {}
                    }
                }
                continue;
            }
        }
        let sub = l.starts_with('→') || l.starts_with("->") || l.starts_with('>') || l.starts_with('+');
        match sec {
            Sec::Labor => {
                if let Some(c) = parse_count(l, sub) {
                    r.labor.push(c);
                }
            }
            Sec::Equip => {
                if let Some(c) = parse_count(l, sub) {
                    r.equip.push(c);
                }
            }
            Sec::Safety => {
                if !r.safety.is_empty() { r.safety.push('\n'); }
                r.safety.push_str(&clean_bullet(l));
            }
            Sec::Work => {
                let w = parse_work(l);
                if !w.desc.is_empty() {
                    r.works.push(w);
                }
            }
            Sec::Plan => {
                r.plan.push_str(&clean_bullet(l));
                r.plan.push('\n');
            }
            Sec::Issue => {
                r.issues_auto.push_str(&clean_bullet(l));
                r.issues_auto.push('\n');
            }
            Sec::None => {}
        }
    }
    for s in [&mut r.plan, &mut r.summary, &mut r.issues_auto] {
        *s = s.trim().to_string();
    }
}

// ===================== Tổng hợp =====================
#[derive(Clone, Copy, PartialEq)]
pub enum Period {
    Day,
    Week,
    Month,
    All,
}
impl Period {
    pub fn range(self, d: NaiveDate) -> (NaiveDate, NaiveDate) {
        match self {
            Period::Day => (d, d),
            Period::Week => {
                let s = d - chrono::Duration::days(d.weekday().num_days_from_monday() as i64);
                (s, s + chrono::Duration::days(6))
            }
            Period::Month => {
                let s = NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap();
                let n = if d.month() == 12 { NaiveDate::from_ymd_opt(d.year() + 1, 1, 1) } else { NaiveDate::from_ymd_opt(d.year(), d.month() + 1, 1) }.unwrap();
                (s, n - chrono::Duration::days(1))
            }
            Period::All => (NaiveDate::MIN, NaiveDate::MAX),
        }
    }
}

pub struct Agg {
    pub days: usize,
    pub labor: Vec<(String, f32, f32)>,  // tên, tổng công (người×ngày), max/ngày
    pub equip: Vec<(String, f32, f32)>,  // tên, tổng ca, max/ngày
    pub labor_total: f32,
    pub equip_total: f32,
    pub works: Vec<WorkAgg>,
    pub issues: Vec<(NaiveDate, String)>,
}
pub struct WorkAgg {
    pub desc: String,
    pub done: Option<f32>,
    pub total: Option<f32>,
    pub pct: Option<f32>,
    pub gain: Option<f32>, // tăng trong kỳ (theo lũy kế)
    pub last: NaiveDate,
}

pub fn work_key(desc: &str) -> String {
    fold(desc).split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn aggregate(reports: &[Report], a: NaiveDate, b: NaiveDate) -> Agg {
    let mut rs: Vec<&Report> = reports.iter().filter(|r| r.date.is_some()).collect();
    rs.sort_by_key(|r| r.date);
    let inp: Vec<&&Report> = rs.iter().filter(|r| { let d = r.date.unwrap(); d >= a && d <= b }).collect();
    let mut labor: Vec<(String, f32, f32)> = vec![];
    let mut equip: Vec<(String, f32, f32)> = vec![];
    let add = |v: &mut Vec<(String, f32, f32)>, c: &Count| {
        let name = if c.sub { format!("   → {}", c.name) } else { c.name.clone() };
        match v.iter_mut().find(|x| x.0.to_lowercase() == name.to_lowercase()) {
            Some(x) => { x.1 += c.qty; x.2 = x.2.max(c.qty); }
            None => v.push((name, c.qty, c.qty)),
        }
    };
    let mut issues = vec![];
    for r in &inp {
        for c in &r.labor { add(&mut labor, c); }
        for c in &r.equip { add(&mut equip, c); }
        let iss = r.all_issues();
        if !iss.is_empty() { issues.push((r.date.unwrap(), iss)); }
    }
    // công việc: lũy kế mới nhất trong kỳ và mức tăng so với trước kỳ
    let mut works: Vec<WorkAgg> = vec![];
    for r in &inp {
        for w in &r.works {
            let k = work_key(&w.desc);
            let before = rs.iter().filter(|x| x.date.unwrap() < a).flat_map(|x| x.works.iter()).filter(|x| work_key(&x.desc) == k).filter_map(|x| x.done).last();
            match works.iter_mut().find(|x| work_key(&x.desc) == k) {
                Some(x) => {
                    x.done = w.done.or(x.done);
                    x.total = w.total.or(x.total);
                    x.pct = w.pct.or(x.pct);
                    x.last = r.date.unwrap();
                }
                None => works.push(WorkAgg { desc: w.desc.clone(), done: w.done, total: w.total, pct: w.pct, gain: None, last: r.date.unwrap() }),
            }
            if let Some(x) = works.iter_mut().find(|x| work_key(&x.desc) == k) {
                // tăng trong kỳ = lũy kế cuối kỳ − lũy kế trước kỳ (hoặc lũy kế báo cáo đầu tiên trong kỳ nếu chưa có trước đó)
                let first_in = inp.iter().flat_map(|y| y.works.iter()).filter(|y| work_key(&y.desc) == k).filter_map(|y| y.done).next();
                x.gain = match (x.done, before.or(first_in)) {
                    (Some(d), Some(b0)) => Some(d - b0),
                    _ => None,
                };
            }
        }
    }
    Agg {
        days: inp.len(),
        labor_total: inp.iter().map(|r| r.labor_total()).sum::<f32>() + 0.0,
        equip_total: inp.iter().map(|r| r.equip_total()).sum::<f32>() + 0.0,
        labor,
        equip,
        works,
        issues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const MAU: &str = "Báo cáo @Quách Tư Hoài @Nguyễn Thế Cường BÁO CÁO CV: Ngày 7/12/2026
 - Thời gian làm việc : từ 7h đến 18h
- Thời Tiết : bình thường ; nhiệt độ 23•
1: Nhân lực:
- CHT : 01
- TPTK : 01
- Hồ sơ :01
- Thủ kho:02
- Trắc đạc : 01
- Công nhân: 14
 → Lắp đặt: 7người
→ Gia công : 7 người
2: Thiết bị , máy móc:
 - Xe bum :02
 - Xe cẩu 15 tấn : 01
- xe cẩu kato 50T: 01
- Xe cẩu 10 tấn:01
3: công tác an toàn: Kiểm tra trang thiết bị an toàn trước khi thi công
4: công việc :
 - Lắp đặt lam alu trục 35 → 36 : lũy kế 8 /20 FAB đạt 5%
- lắp đặt lam alu ghép đốt 1 +2 trục 36→ 37 : lũy kế 12 /21 đạt 55%
- lắp đặt lam alu ghép đốt 1+2 trục 37→ 38 : Lũy kế 13/21 đạt 55%
- Lắp đặt lam alu ghép đốt 1 +2 trục 38→ 39: lũy kế 3/21 đạt 3%
*** Vậy tổng hôm nay lắp đặt được các trục 37→ 38, 38→ 39 : 22 FAB
*** Kế hoạch triển khai ngày 8/12 - lắp đặt hệ lam ghép đốt 1+ đốt 2 trục 38 → 39
-Tổ hợp gia công ngoài bãi ghép các FAB 1+2 trục 38→ 39, 39→ 40";

    #[test]
    fn doc_bao_cao_mau() {
        let mut r = Report { raw: MAU.into(), ..Default::default() };
        parse_into(&mut r, 2026);
        assert_eq!(r.date, NaiveDate::from_ymd_opt(2026, 12, 7));
        assert_eq!(r.time, "từ 7h đến 18h");
        assert!(r.weather.starts_with("bình thường"));
        assert_eq!(r.labor.len(), 8, "{:?}", r.labor);
        assert_eq!(r.labor_total(), 20.0);
        assert!(r.labor.iter().any(|c| c.name == "Lắp đặt" && c.sub && c.qty == 7.0));
        assert_eq!(r.equip.len(), 4, "{:?}", r.equip);
        assert_eq!(r.equip_total(), 5.0);
        assert!(r.safety.starts_with("Kiểm tra"));
        assert_eq!(r.works.len(), 4, "{:?}", r.works);
        assert_eq!(r.works[0].desc, "Lắp đặt lam alu trục 35 → 36");
        assert_eq!((r.works[0].done, r.works[0].total, r.works[0].pct), (Some(8.0), Some(20.0), Some(5.0)));
        assert_eq!((r.works[2].done, r.works[2].total), (Some(13.0), Some(21.0)));
        assert!(r.summary.contains("22 FAB"));
        assert!(r.plan.contains("Tổ hợp gia công"), "{}", r.plan);
    }

    #[test]
    fn tong_hop() {
        let mut a = Report { id: 1, raw: MAU.into(), ..Default::default() };
        parse_into(&mut a, 2026);
        let mut b = Report { id: 2, raw: MAU.replace("7/12/2026", "8/12/2026").replace("lũy kế 8 /20", "lũy kế 11 /20"), ..Default::default() };
        b.issues = "Xe cẩu 15 tấn hỏng thủy lực".into();
        parse_into(&mut b, 2026);
        let (s, e) = Period::Week.range(NaiveDate::from_ymd_opt(2026, 12, 8).unwrap());
        let g = aggregate(&[a, b], s, e);
        assert_eq!(g.days, 2);
        assert_eq!(g.labor_total, 40.0);
        let w = g.works.iter().find(|w| w.desc.starts_with("Lắp đặt lam alu trục 35")).unwrap();
        assert_eq!(w.done, Some(11.0));
        assert_eq!(w.gain, Some(3.0));
        assert_eq!(g.issues.len(), 1);
    }
}
