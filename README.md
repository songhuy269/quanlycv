# Quản lý công việc — ứng dụng Windows (Rust)

Ứng dụng chạy trực tiếp trên Windows 10/11, **không cần trình duyệt, không cần cài đặt**.

**Tải về:** [Releases](https://github.com/songhuy269/quanlycv/releases/latest) → `QuanLyCongViec_App.zip` (giải nén, chạy `QuanLyCongViec_App.exe`)

## Sử dụng
- Đặt `QuanLyCongViec.exe` vào một thư mục riêng (vd `D:\QuanLyCongViec\`) rồi nháy đúp.
- Dữ liệu tự lưu vào `du_lieu_congviec.json` cạnh file exe (kèm bản sao lưu `.bak.json`).
  Ảnh mẫu vật liệu lưu trong thư mục `anh_mau\`. Sao lưu / chuyển máy: copy cả thư mục.
- Lần đầu Windows có thể cảnh báo SmartScreen → **More info** → **Run anyway**.

## Chức năng
- **Tổng quan:** % tiến độ từng dự án, việc trễ hạn, việc hôm nay, biểu đồ Gantt tổng thể.
- **Dự án:** Bản vẽ shop / Bóc BOQ / Mẫu vật liệu–màu / Bản vẽ sản xuất / Tiến độ.
  Tự thêm, đổi tên, sắp xếp, xóa hạng mục. Hạng mục dạng **ô mẫu**: màu, mã RAL (chọn nhanh), ảnh mẫu vật liệu.
- **Tiến độ (Gantt):** kéo thanh để dời ngày, kéo mép phải để kéo dài / rút ngắn.
- **Lịch tuần nhân sự:** kéo thẻ giữa ngày / người; giữ **Ctrl** khi thả để sao chép; nháy đúp ô trống để thêm.
- **Lịch theo giờ:** kiểu Google Calendar — bấm ô trống tạo việc, kéo dời, kéo mép dưới đổi thời lượng.
- Mỗi đầu việc có **Thông tin thêm** — tự đặt tên trường (Số bản vẽ, Khối lượng, Link file…).
- **Xuất Excel** (3 sheet) và **Xuất PDF** (A4 ngang, tiếng Việt).

## Build từ mã nguồn
GitHub Actions tự build exe mỗi lần đẩy lên nhánh `main`. Build tay: cài Rust rồi `cargo build --release`.
