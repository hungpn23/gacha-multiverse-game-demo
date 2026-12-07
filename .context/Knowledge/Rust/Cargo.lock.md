---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Cargo.lock

**Mức độ nắm:** Chưa đánh giá.

## Định nghĩa

`Cargo.lock` là file Cargo ghi để lưu các phiên bản thư viện đã chọn, bao gồm các thư viện gián tiếp. Khi build lại, Cargo có thể dùng kết quả đã lưu nếu các yêu cầu trong manifest vẫn phù hợp. Game ghim trực tiếp `rand` ở `0.10.4`, còn lockfile ghi cả phiên bản cụ thể của các dependency mà `rand` cần. [Cargo.toml và Cargo.lock](https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html)

## Ví dụ chạy riêng

Cần Cargo, Rust hỗ trợ edition 2024 và `rand` 0.10.4 từ cache hoặc mạng. Từ root repo, chạy `mkdir -p tmp/cargo-lock-demo/src`. Tạo `tmp/cargo-lock-demo/Cargo.toml`.

```toml
[package]
name = "cargo-lock-demo"
version = "0.1.0"
edition = "2024"

[dependencies]
rand = { version = "=0.10.4", default-features = false, features = ["std"] }
```

Chép chương trình kiểm tra khoảng rút số hợp lệ vào `tmp/cargo-lock-demo/src/main.rs`.

```rust
use rand::distr::Uniform;

fn main() {
    println!("{}", Uniform::new(0, 100).is_ok());
}
```

Chạy `cargo run --manifest-path tmp/cargo-lock-demo/Cargo.toml`. Kết quả dự kiến là `true`. Mở `tmp/cargo-lock-demo/Cargo.lock` để tìm `rand` ở bản `0.10.4` và `rand_core` ở phiên bản Cargo đã chọn. Chạy lại với `cargo run --locked --manifest-path tmp/cargo-lock-demo/Cargo.toml` để yêu cầu Cargo dùng file đã khóa.

## Thử lỗi

Đổi `version` của package ví dụ từ `"0.1.0"` thành `"0.1.1"` và chạy lại có `--locked`. Cargo báo lockfile cần cập nhật trước khi gọi compiler. Khôi phục manifest rồi đổi `Uniform::new(0, 100)` thành `Uniform::new(0)`. Lockfile vẫn dùng được, còn compiler báo E0061 do thiếu đối số giới hạn trên.

## Liên hệ

- [[Knowledge/Rust/Cargo dependencies|Cargo dependencies]] giải thích cách khai báo các phiên bản Cargo được phép chọn.
- [[Knowledge/Bevy/Component design#Kiểm tra|Kiểm tra ví dụ Component design]] dùng bản sao lockfile của game để giữ các phiên bản đã chốt khi chạy offline.
