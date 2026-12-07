---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Cargo.toml

**Mức độ nắm:** Chưa đánh giá.

## Định nghĩa

`Cargo.toml` là manifest, tức file cấu hình mà Cargo đọc để biết tên, phiên bản, các thư viện cần dùng và cách biên dịch package. File dùng định dạng TOML. `[package]` mở phần mô tả package. `name` đặt tên package và cũng là tên chương trình mặc định khi Cargo tìm thấy `src/main.rs`. `version` ghi phiên bản của chính package. Trong game, hai giá trị này là `demo-game` và `0.1.0`. [Định dạng manifest của Cargo](https://doc.rust-lang.org/cargo/reference/manifest.html)

## Ví dụ chạy riêng

Cần Cargo và Rust hỗ trợ edition 2024. Từ thư mục gốc repo, chạy `mkdir -p tmp/cargo-manifest-demo/src`. Tạo `tmp/cargo-manifest-demo/Cargo.toml` với phần `[package]` tương tự game.

```toml
[package]
name = "cargo-manifest-demo"
version = "0.1.0"
edition = "2024"
```

Chép đoạn sau vào `tmp/cargo-manifest-demo/src/main.rs`. Chương trình in tên và phiên bản mà Cargo lấy từ manifest khi biên dịch.

```rust
fn main() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}
```

Chạy `cargo run --manifest-path tmp/cargo-manifest-demo/Cargo.toml` từ root. Dòng kết quả dự kiến là `cargo-manifest-demo 0.1.0`. Đổi `version` thành `"0.1.1"` rồi chạy lại để thấy kết quả đổi theo.

## Thử lỗi

Đổi tên hàm `main` thành `start` trong ví dụ. Cargo vẫn tìm thấy `src/main.rs`, rồi compiler báo E0601 vì chương trình thiếu hàm `main`. Nếu xóa dòng `name` trong manifest, Cargo báo thiếu trường `package.name` trước bước biên dịch.

## Liên hệ

- [[Knowledge/Rust/main|main]] giải thích điểm bắt đầu của chương trình mà Cargo chạy.
- [[Knowledge/Rust/Rust edition|Rust edition]] giải thích trường `edition` trong `[package]`.
- [[Knowledge/Rust/Cargo dependencies|Cargo dependencies]] và [[Knowledge/Rust/Cargo profiles|Cargo profiles]] giải thích các bảng khai báo thư viện và cấu hình biên dịch.
