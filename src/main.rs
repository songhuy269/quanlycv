// Công cụ quản lý công việc & dự án
// Chạy: cargo run --release  → tự mở trình duyệt tại http://127.0.0.1:8686
use axum::{
    body::Bytes,
    extract::State,
    http::{header, StatusCode},
    response::{Html, IntoResponse},
    routing::get,
    Json, Router,
};
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook};
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Arc};
use tokio::sync::Mutex;

const INDEX: &str = include_str!("../static/index.html");

struct App {
    path: PathBuf,
    lock: Mutex<()>,
}

fn data_path() -> PathBuf {
    let dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    dir.join("du_lieu_congviec.json")
}

async fn load(app: &App) -> Value {
    match tokio::fs::read_to_string(&app.path).await {
        Ok(s) => serde_json::from_str(&s).unwrap_or(json!({})),
        Err(_) => json!({}),
    }
}

async fn get_data(State(app): State<Arc<App>>) -> Json<Value> {
    let _g = app.lock.lock().await;
    Json(load(&app).await)
}

async fn put_data(State(app): State<Arc<App>>, body: Bytes) -> impl IntoResponse {
    let v: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => return (StatusCode::BAD_REQUEST, e.to_string()),
    };
    let _g = app.lock.lock().await;
    // Lưu file tạm rồi đổi tên để không hỏng dữ liệu khi mất điện
    let tmp = app.path.with_extension("json.tmp");
    let txt = serde_json::to_string_pretty(&v).unwrap();
    if let Err(e) = tokio::fs::write(&tmp, txt).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    // Sao lưu bản trước
    let _ = tokio::fs::copy(&app.path, app.path.with_extension("bak.json")).await;
    match tokio::fs::rename(&tmp, &app.path).await {
        Ok(_) => (StatusCode::OK, "ok".into()),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

fn s(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}
fn arr<'a>(v: &'a Value, k: &str) -> Vec<&'a Value> {
    v.get(k).and_then(|a| a.as_array()).map(|a| a.iter().collect()).unwrap_or_default()
}
fn fields_text(v: &Value) -> String {
    arr(v, "fields")
        .iter()
        .filter(|f| !s(f, "k").is_empty() || !s(f, "v").is_empty())
        .map(|f| format!("{}: {}", s(f, "k"), s(f, "v")))
        .collect::<Vec<_>>()
        .join("\n")
}
fn status_vn(x: &str) -> &str {
    match x {
        "todo" => "Chưa làm",
        "doing" => "Đang làm",
        "review" => "Chờ duyệt",
        "done" => "Hoàn thành",
        _ => x,
    }
}

fn build_xlsx(d: &Value) -> Result<Vec<u8>, rust_xlsxwriter::XlsxError> {
    let mut wb = Workbook::new();
    let head = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0x1F4E79))
        .set_font_color(Color::White)
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center)
        .set_text_wrap();
    let cell = Format::new().set_border(FormatBorder::Thin).set_text_wrap().set_align(FormatAlign::Top);
    let title = Format::new().set_bold().set_font_size(14);

    let people: Vec<&Value> = arr(d, "people");
    let pname = |id: &str| {
        people.iter().find(|p| s(p, "id") == id).map(|p| s(p, "name")).unwrap_or_default()
    };
    let projects = arr(d, "projects");
    let prname = |id: &str| {
        projects.iter().find(|p| s(p, "id") == id).map(|p| s(p, "name")).unwrap_or_default()
    };

    // Sheet 1: Tổng quan dự án
    {
        let ws = wb.add_worksheet().set_name("Tong quan du an")?;
        ws.write_with_format(0, 0, "TỔNG QUAN DỰ ÁN", &title)?;
        let h = ["Dự án", "Hạng mục", "Đầu việc", "Phụ trách", "Bắt đầu", "Kết thúc", "Trạng thái", "Tiến độ %", "Thông tin thêm", "Ghi chú"];
        for (i, t) in h.iter().enumerate() {
            ws.write_with_format(2, i as u16, *t, &head)?;
        }
        let w = [22, 22, 30, 16, 12, 12, 13, 10, 32, 30];
        for (i, x) in w.iter().enumerate() {
            ws.set_column_width(i as u16, *x)?;
        }
        let mut r = 3u32;
        for p in &projects {
            for sec in arr(p, "sections") {
                for it in arr(sec, "items") {
                    let row = [
                        s(p, "name"),
                        s(sec, "title"),
                        s(it, "title"),
                        pname(&s(it, "assignee")),
                        s(it, "start"),
                        s(it, "end"),
                        status_vn(&s(it, "status")).to_string(),
                    ];
                    for (i, t) in row.iter().enumerate() {
                        ws.write_with_format(r, i as u16, t, &cell)?;
                    }
                    let pr = it.get("progress").and_then(|x| x.as_f64()).unwrap_or(0.0);
                    ws.write_with_format(r, 7, pr, &cell)?;
                    ws.write_with_format(r, 8, fields_text(it), &cell)?;
                    ws.write_with_format(r, 9, s(it, "note"), &cell)?;
                    r += 1;
                }
            }
        }
        ws.autofilter(2, 0, r.max(3) - 1, 9)?;
        ws.set_freeze_panes(3, 0)?;
    }

    // Sheet 2: Mẫu vật liệu / màu
    {
        let ws = wb.add_worksheet().set_name("Mau vat lieu - mau")?;
        ws.write_with_format(0, 0, "MẪU VẬT LIỆU / MẪU TRÌNH MÀU", &title)?;
        let h = ["Dự án", "Nhóm", "Tên mẫu", "Mã (RAL/...)", "Màu", "Mã HEX", "Vị trí sử dụng", "Trạng thái", "Thông tin thêm"];
        for (i, t) in h.iter().enumerate() {
            ws.write_with_format(2, i as u16, *t, &head)?;
        }
        for (i, x) in [22, 18, 24, 14, 10, 10, 24, 13, 30].iter().enumerate() {
            ws.set_column_width(i as u16, *x)?;
        }
        let mut r = 3u32;
        for p in &projects {
            for sec in arr(p, "sections") {
                if s(sec, "kind") != "swatch" {
                    continue;
                }
                for it in arr(sec, "items") {
                    let hex = s(it, "color");
                    let vals = [s(p, "name"), s(sec, "title"), s(it, "title"), s(it, "code")];
                    for (i, t) in vals.iter().enumerate() {
                        ws.write_with_format(r, i as u16, t, &cell)?;
                    }
                    let c = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0xFFFFFF);
                    ws.write_with_format(r, 4, "", &cell.clone().set_background_color(Color::RGB(c)))?;
                    ws.write_with_format(r, 5, &hex, &cell)?;
                    ws.write_with_format(r, 6, s(it, "location"), &cell)?;
                    ws.write_with_format(r, 7, status_vn(&s(it, "status")), &cell)?;
                    ws.write_with_format(r, 8, fields_text(it), &cell)?;
                    ws.set_row_height(r, 28)?;
                    r += 1;
                }
            }
        }
    }

    // Sheet 3: Công việc nhân sự
    {
        let ws = wb.add_worksheet().set_name("Cong viec nhan su")?;
        ws.write_with_format(0, 0, "CÔNG VIỆC NHÂN SỰ", &title)?;
        let h = ["Ngày", "Nhân sự", "Công việc", "Dự án", "Giờ bắt đầu", "Số giờ", "Trạng thái", "Thông tin thêm", "Ghi chú"];
        for (i, t) in h.iter().enumerate() {
            ws.write_with_format(2, i as u16, *t, &head)?;
        }
        for (i, x) in [12, 18, 34, 22, 11, 8, 13, 30, 30].iter().enumerate() {
            ws.set_column_width(i as u16, *x)?;
        }
        let mut tasks = arr(d, "tasks");
        tasks.sort_by_key(|t| (s(t, "date"), pname(&s(t, "personId"))));
        let mut r = 3u32;
        for t in tasks {
            let vals = [
                s(t, "date"),
                pname(&s(t, "personId")),
                s(t, "title"),
                prname(&s(t, "projectId")),
                s(t, "start"),
                s(t, "hours"),
                status_vn(&s(t, "status")).to_string(),
                fields_text(t),
                s(t, "note"),
            ];
            for (i, v) in vals.iter().enumerate() {
                ws.write_with_format(r, i as u16, v, &cell)?;
            }
            r += 1;
        }
        ws.autofilter(2, 0, r.max(3) - 1, 8)?;
        ws.set_freeze_panes(3, 0)?;
    }
    wb.save_to_buffer()
}

async fn export_xlsx(State(app): State<Arc<App>>) -> impl IntoResponse {
    let d = {
        let _g = app.lock.lock().await;
        load(&app).await
    };
    match build_xlsx(&d) {
        Ok(buf) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
                (header::CONTENT_DISPOSITION, "attachment; filename=\"BaoCao_CongViec.xlsx\""),
            ],
            buf,
        )
            .into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[tokio::main]
async fn main() {
    let app = Arc::new(App { path: data_path(), lock: Mutex::new(()) });
    println!("Dữ liệu lưu tại: {}", app.path.display());
    let router = Router::new()
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/data", get(get_data).put(put_data))
        .route("/api/export.xlsx", get(export_xlsx))
        .with_state(app);
    let port = std::env::var("PORT").unwrap_or_else(|_| "8686".into());
    let addr = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await.expect("Không mở được cổng");
    let url = format!("http://{addr}");
    println!("Đang chạy: {url}  (Ctrl+C để tắt)");
    if std::env::var("NO_BROWSER").is_err() {
        let _ = webbrowser::open(&url);
    }
    axum::serve(listener, router).await.unwrap();
}
