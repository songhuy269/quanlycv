# Quản lý công việc (Rust)

**Tải file exe:** vào mục [Releases](https://github.com/songhuy269/quanlycv/releases/latest) → tải `QuanLyCongViec.exe`.


## Cài đặt lần đầu
1. Cài Rust: https://rustup.rs (Windows: tải rustup-init.exe, chọn mặc định).
2. Mở Terminal/CMD tại thư mục này, chạy:
   cargo build --release
3. File chạy nằm ở: target/release/quanly-congviec(.exe)
   Copy file này ra đâu cũng được (vd: Desktop). Không cần cài gì thêm.

## Sử dụng
- Nháy đúp file chạy → trình duyệt tự mở http://127.0.0.1:8686
- Dữ liệu tự lưu vào `du_lieu_congviec.json` cạnh file chạy (kèm bản sao lưu `.bak.json`).
  Sao lưu / chuyển máy: chỉ cần copy file này.
- Dùng chung trong văn phòng: đặt biến môi trường PORT nếu muốn đổi cổng.

## Chức năng
- Tổng quan: % tiến độ từng dự án, việc trễ hạn, việc hôm nay, Gantt tổng thể.
- Dự án: các hạng mục Bản vẽ shop / BOQ / Mẫu vật liệu-màu / Bản vẽ sản xuất / Tiến độ.
  Tự thêm, đổi tên, xóa hạng mục. Hạng mục dạng "ô mẫu" để đặt màu RAL, ảnh mẫu vật liệu.
- Tiến độ (Gantt): kéo thanh để dời ngày, kéo mép phải để kéo dài/rút ngắn.
- Lịch tuần nhân sự: kéo thẻ giữa ngày/người, giữ Ctrl khi thả để sao chép.
- Lịch theo giờ: giống Google Calendar, bấm ô trống tạo việc, kéo dời, kéo mép dưới đổi thời lượng.
- Mọi đầu việc có "Thông tin thêm": tự đặt tên trường (Số bản vẽ, Khối lượng, Link file...).
- Xuất Excel (3 sheet) và Xuất PDF (báo cáo A4 ngang → chọn "Lưu dưới dạng PDF").
