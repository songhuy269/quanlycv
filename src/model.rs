use chrono::{Datelike, Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub type Rgb = [u8; 3];

pub const PALETTE: [Rgb; 10] = [
    [26, 115, 232], [232, 113, 10], [24, 128, 56], [217, 48, 37], [147, 52, 230],
    [0, 137, 123], [194, 24, 91], [95, 99, 104], [249, 171, 0], [57, 73, 171],
];

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Todo,
    Doing,
    Review,
    Done,
}
impl Status {
    pub const ALL: [Status; 4] = [Status::Todo, Status::Doing, Status::Review, Status::Done];
    pub fn vn(self) -> &'static str {
        match self {
            Status::Todo => "Chưa làm",
            Status::Doing => "Đang làm",
            Status::Review => "Chờ duyệt",
            Status::Done => "Hoàn thành",
        }
    }
    pub fn color(self) -> Rgb {
        match self {
            Status::Todo => [96, 125, 139],
            Status::Doing => [21, 101, 192],
            Status::Review => [230, 81, 0],
            Status::Done => [46, 125, 50],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Field {
    pub k: String,
    pub v: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Person {
    pub id: u64,
    pub name: String,
    pub role: String,
    pub color: Rgb,
}
impl Default for Person {
    fn default() -> Self {
        Person { id: 0, name: String::new(), role: String::new(), color: PALETTE[0] }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Item {
    pub id: u64,
    pub title: String,
    pub assignee: u64, // cũ: 1 người (giữ để đọc dữ liệu cũ)
    pub assignees: Vec<u64>,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    pub status: Status,
    pub progress: f32,
    pub note: String,
    pub fields: Vec<Field>,
    // dạng ô mẫu
    pub code: String,
    pub color: Option<Rgb>,
    pub location: String,
    pub img: String, // tên file trong thư mục anh_mau
}
impl Item {
    pub fn pct(&self) -> f32 {
        if self.status == Status::Done { 100.0 } else { self.progress }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    List,
    Swatch,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Section {
    pub id: u64,
    pub title: String,
    pub kind: Kind,
    pub items: Vec<Item>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub client: String,
    pub color: Rgb,
    pub sections: Vec<Section>,
}
impl Default for Project {
    fn default() -> Self {
        Project { id: 0, name: String::new(), client: String::new(), color: PALETTE[4], sections: vec![] }
    }
}
impl Project {
    pub fn progress(&self) -> f32 {
        let its: Vec<&Item> = self.sections.iter().filter(|s| s.kind == Kind::List).flat_map(|s| &s.items).collect();
        if its.is_empty() { return 0.0; }
        its.iter().map(|i| i.pct()).sum::<f32>() / its.len() as f32
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub person: u64,
    pub project: u64,
    pub date: NaiveDate,
    pub start_min: Option<u32>, // phút trong ngày
    pub hours: f32,
    pub status: Status,
    pub note: String,
    pub fields: Vec<Field>,
}
impl Default for Task {
    fn default() -> Self {
        Task {
            id: 0, title: String::new(), person: 0, project: 0, date: today(), start_min: None,
            hours: 1.0, status: Status::Todo, note: String::new(), fields: vec![],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Data {
    pub next_id: u64,
    pub people: Vec<Person>,
    pub projects: Vec<Project>,
    pub tasks: Vec<Task>,
}

impl Data {
    pub fn nid(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
    pub fn person(&self, id: u64) -> Option<&Person> {
        self.people.iter().find(|p| p.id == id)
    }
    pub fn project(&self, id: u64) -> Option<&Project> {
        self.projects.iter().find(|p| p.id == id)
    }
    pub fn pname(&self, id: u64) -> String {
        self.person(id).map(|p| p.name.clone()).unwrap_or_default()
    }
    pub fn names(&self, ids: &[u64]) -> String {
        ids.iter().filter_map(|i| self.person(*i)).map(|p| p.name.clone()).collect::<Vec<_>>().join(", ")
    }
    pub fn migrate(&mut self) {
        for i in self.projects.iter_mut().flat_map(|p| p.sections.iter_mut()).flat_map(|s| s.items.iter_mut()) {
            if i.assignees.is_empty() && i.assignee != 0 {
                i.assignees.push(i.assignee);
            }
            i.assignee = i.assignees.first().copied().unwrap_or(0);
        }
    }
    pub fn prname(&self, id: u64) -> String {
        self.project(id).map(|p| p.name.clone()).unwrap_or_default()
    }
    pub fn default_sections(&mut self) -> Vec<Section> {
        [("Bản vẽ shop", Kind::List), ("Bóc BOQ khối lượng", Kind::List), ("Mẫu vật liệu / mẫu màu", Kind::Swatch), ("Bản vẽ sản xuất", Kind::List)]
            .into_iter()
            .map(|(t, k)| Section { id: self.nid(), title: t.into(), kind: k, items: vec![] })
            .collect()
    }

    pub fn seed() -> Data {
        let mut d = Data::default();
        let wk = monday(today());
        let names = [("Anh Tuấn", "Kỹ sư shop"), ("Chị Lan", "QS - BOQ"), ("Minh", "Họa viên")];
        let mut pids = vec![];
        for (i, (n, r)) in names.iter().enumerate() {
            let id = d.nid();
            pids.push(id);
            d.people.push(Person { id, name: n.to_string(), role: r.to_string(), color: PALETTE[i] });
        }
        let mut secs = d.default_sections();
        let it = |d: &mut Data, t: &str, a: u64, s: i64, e: i64, st: Status, pg: f32| Item {
            id: d.nid(), title: t.into(), assignee: a, assignees: vec![a], start: Some(wk + Duration::days(s)), end: Some(wk + Duration::days(e)),
            status: st, progress: pg, ..Default::default()
        };
        secs[0].items = vec![it(&mut d, "Shop kết cấu thép khung chính", pids[0], 0, 6, Status::Doing, 40.0), it(&mut d, "Shop xà gồ, giằng", pids[2], 4, 10, Status::Todo, 0.0)];
        secs[1].items = vec![it(&mut d, "BOQ thép hình", pids[1], 0, 3, Status::Review, 90.0), it(&mut d, "BOQ tôn lợp, vách", pids[1], 3, 7, Status::Todo, 0.0)];
        secs[3].items = vec![it(&mut d, "Bản vẽ gia công cột", pids[2], 7, 13, Status::Todo, 0.0)];
        let sw = |d: &mut Data, t: &str, c: &str, col: Rgb, loc: &str, f: Vec<Field>| Item {
            id: d.nid(), title: t.into(), code: c.into(), color: Some(col), location: loc.into(), fields: f, ..Default::default()
        };
        secs[2].items = vec![
            sw(&mut d, "Sơn khung thép", "RAL 7035", [0xcb, 0xd0, 0xcc], "Khung chính", vec![Field { k: "Hãng".into(), v: "Jotun".into() }]),
            sw(&mut d, "Tôn lợp", "RAL 9002", [0xe7, 0xeb, 0xda], "Mái", vec![Field { k: "Độ dày".into(), v: "0.47mm".into() }]),
            sw(&mut d, "Diềm mái", "RAL 5015", [0x22, 0x71, 0xb3], "Diềm", vec![]),
        ];
        let pj = d.nid();
        d.projects.push(Project { id: pj, name: "Nhà xưởng ABC".into(), client: "Công ty ABC".into(), color: PALETTE[4], sections: secs });
        let tasks = [
            ("Vẽ shop cột C1-C6", 0, 0, 8 * 60, 4.0, Status::Done),
            ("Kiểm tra liên kết", 0, 1, 13 * 60 + 30, 3.0, Status::Doing),
            ("Bóc khối lượng thép", 1, 0, 8 * 60, 8.0, Status::Doing),
            ("Họp với chủ đầu tư", 1, 2, 9 * 60, 2.0, Status::Todo),
            ("Triển khai bản vẽ xà gồ", 2, 1, 8 * 60, 4.0, Status::Todo),
        ];
        for (t, p, day, s, h, st) in tasks {
            let id = d.nid();
            d.tasks.push(Task { id, title: t.into(), person: pids[p], project: pj, date: wk + Duration::days(day), start_min: Some(s), hours: h, status: st, ..Default::default() });
        }
        d
    }
}

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}
pub fn monday(d: NaiveDate) -> NaiveDate {
    d - Duration::days(d.weekday().num_days_from_monday() as i64)
}
pub const DOW: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
pub fn dm(d: NaiveDate) -> String {
    d.format("%d/%m").to_string()
}
pub fn dmo(d: Option<NaiveDate>) -> String {
    d.map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default()
}
pub fn hm(m: u32) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}

pub fn data_dir() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| PathBuf::from("."))
}
pub fn data_file() -> PathBuf {
    data_dir().join("du_lieu_congviec.json")
}
pub fn img_dir() -> PathBuf {
    data_dir().join("anh_mau")
}

pub fn load() -> Data {
    match std::fs::read_to_string(data_file()) {
        Ok(s) => serde_json::from_str::<Data>(&s).map(|mut d| { d.migrate(); d }).unwrap_or_else(|e| {
            let bad = data_dir().join("du_lieu_congviec_LOI.json");
            let _ = std::fs::copy(data_file(), bad);
            eprintln!("Lỗi đọc dữ liệu: {e}");
            Data::seed()
        }),
        Err(_) => Data::seed(),
    }
}
pub fn save(d: &Data) -> std::io::Result<()> {
    let f = data_file();
    let tmp = f.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(d).unwrap())?;
    if f.exists() {
        let _ = std::fs::copy(&f, data_dir().join("du_lieu_congviec.bak.json"));
    }
    std::fs::rename(tmp, f)
}

pub const RAL: [(&str, Rgb, &str); 22] = [
    ("RAL 1013", [0xe3, 0xd9, 0xc6], "Trắng ngà"), ("RAL 1015", [0xe6, 0xd2, 0xb5], "Ngà nhạt"), ("RAL 1021", [0xf6, 0xb6, 0x00], "Vàng"),
    ("RAL 2004", [0xe7, 0x5b, 0x12], "Cam"), ("RAL 3000", [0xa7, 0x29, 0x20], "Đỏ"), ("RAL 3020", [0xc1, 0x12, 0x1c], "Đỏ giao thông"),
    ("RAL 5010", [0x0e, 0x4c, 0x8b], "Xanh dương"), ("RAL 5012", [0x00, 0x89, 0xb6], "Xanh nhạt"), ("RAL 5015", [0x22, 0x71, 0xb3], "Xanh trời"),
    ("RAL 6005", [0x11, 0x42, 0x32], "Xanh rêu"), ("RAL 6018", [0x61, 0x99, 0x3b], "Xanh lá"), ("RAL 7001", [0x8c, 0x96, 0x9d], "Xám bạc"),
    ("RAL 7016", [0x38, 0x3e, 0x42], "Xám than"), ("RAL 7024", [0x45, 0x49, 0x4e], "Xám graphite"), ("RAL 7035", [0xcb, 0xd0, 0xcc], "Xám nhạt"),
    ("RAL 7040", [0x9d, 0xa3, 0xa6], "Xám cửa sổ"), ("RAL 8017", [0x45, 0x30, 0x2b], "Nâu socola"), ("RAL 9002", [0xe7, 0xeb, 0xda], "Trắng xám"),
    ("RAL 9005", [0x0a, 0x0a, 0x0d], "Đen"), ("RAL 9006", [0xa5, 0xa8, 0xa6], "Nhôm bạc"), ("RAL 9010", [0xf1, 0xed, 0xe1], "Trắng"),
    ("RAL 9016", [0xf1, 0xf0, 0xea], "Trắng giao thông"),
];
