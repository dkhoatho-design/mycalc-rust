# MYCALC 580X EDU — Rust Native Edition (`v1.3.1`)

Phiên bản **MYCALC 580X EDU** viết hoàn toàn bằng **Rust thuần (Zero External Crates — chỉ dùng `std`)** nhằm đạt tốc độ tính toán cấp micro giây (`µs`), kích thước file `.exe` siêu gọn và chạy độc lập 100% ngoại tuyến không cần Internet hay runtime ngoài.

## Kiến trúc
- [`src/math.rs`](src/math.rs): Lõi toán học chính xác (phân số rút gọn, căn thức, bội số $\pi$, số phức $a+bi$ / $r\angle\theta$, đạo hàm, tích phân Simpson thích nghi, tổng $\sum$, giải phương trình Newton-Raphson `SOLVE`, phân tích thừa số nguyên tố `FACT`, đổi độ-phút-giây `°′″`, chia lấy dư `÷R`, `GCD/LCM`, `nPr/nCr`).
- [`src/solvers.rs`](src/solvers.rs): Bộ giải 12 chế độ (Hệ cơ số, Ma trận 2×2/3×3, Vectơ Oxyz, Thống kê 1 biến, Bảng giá trị $f(x)$, PT bậc 2/3 & Hệ 2/3 ẩn, Bất PT bậc 2/3, **TVM Tài chính** [Lãi đơn, Lãi kép, TT hàng kỳ], **GEOM Hình học** [Khoảng cách, Góc, Giao điểm, MP qua 3 điểm, Vị trí tương đối], Sổ tay công thức Toán–Lý–Hóa).
- [`src/server.rs`](src/server.rs): Máy chủ HTTP + JSON API đa luồng nội bộ viết bằng `std::net::TcpListener`, nhúng trực tiếp giao diện chuẩn sách giáo khoa ([`ui/index.html`](ui/index.html)) vào file thực thi duy nhất bằng `include_str!`.
- [`src/json.rs`](src/json.rs): Bộ mã hóa JSON và giải mã form UTF-8 không phụ thuộc thư viện ngoài.
- [`src/main.rs`](src/main.rs): Điểm khởi chạy đa chế độ (App cửa sổ độc lập, CLI `--eval`, hoặc Server `--serve`).

## Cách chạy & biên dịch

```powershell
# Chạy toàn bộ unit test của lõi Rust
cargo test

# Biên dịch bản phát hành tối ưu kích thước (LTO + strip)
cargo build --release

# Mở giao diện máy tính độc lập
.\target\release\mycalc-rust.exe

# Tính nhanh qua dòng lệnh (CLI)
.\target\release\mycalc-rust.exe --eval "sqrt(9) + 1/2"
.\target\release\mycalc-rust.exe --eval "integ(x^2, 0, 1)"

# Khởi chạy chế độ máy chủ cục bộ trên cổng tùy chọn
.\target\release\mycalc-rust.exe --serve 8780
```

## Bản quyền
- **Phần mềm:** MYCALC ver1.3.1 (Freeware — Rust Native)
- **Tác giả:** Đoàn Khoa Thọ — THPT Châu Văn Liêm
- **Liên hệ:** `dkthocvl@gmail.com`
