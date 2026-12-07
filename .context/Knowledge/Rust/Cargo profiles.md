---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Cargo profiles

**Mức độ nắm:** Chưa đánh giá.

## Định nghĩa

Profile là nhóm thiết lập Cargo đưa cho compiler. `cargo run` mặc định dùng `dev`, còn `cargo run --release` dùng `release`. `opt-level` đặt mức tối ưu mã. `1` là mức cơ bản và `3` là mức cao nhất trong các giá trị số. Trong game, `[profile.dev]` đặt mức `1`. Bảng `[profile.dev.package."*"]` đặt riêng mức `3` cho thư viện ngoài workspace. Mức cao hơn có thể làm mã chạy nhanh hơn và tăng thời gian biên dịch lại phần được tối ưu. [Cargo Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)

## Ví dụ chạy riêng

Cần Cargo, Rust hỗ trợ edition 2024 và `chacha20` 0.10.2 từ cache hoặc mạng. Từ root repo, chạy `mkdir -p tmp/cargo-profiles-demo/src`. Tạo `tmp/cargo-profiles-demo/Cargo.toml` với hai mức tối ưu giống game.

```toml
[package]
name = "cargo-profiles-demo"
version = "0.1.0"
edition = "2024"

[dependencies]
chacha20 = { version = "=0.10.2", features = ["rng"] }

[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

Chép chương trình in số hàng vào `tmp/cargo-profiles-demo/src/main.rs`. Thư viện được khai báo để quan sát lệnh biên dịch thư viện bên cạnh lệnh biên dịch chương trình.

```rust
fn main() {
    let row: u8 = 7;

    println!("Hàng {row}");
}
```

Lần build đầu, chạy `cargo run -v --manifest-path tmp/cargo-profiles-demo/Cargo.toml`. Dòng biên dịch `chacha20` có `-C opt-level=3`, dòng biên dịch `cargo_profiles_demo` có `-C opt-level=1`. Chương trình in `Hàng 7`. Giá trị in ra dùng để kiểm tra chương trình chạy, còn mức tối ưu được kiểm tra ở lệnh compiler. Những lần chạy sau Cargo có thể dùng lại kết quả biên dịch.

## Thử lỗi

Đổi `7` thành `300`. Compiler báo literal vượt giới hạn kiểu `u8` trong cả `dev` lẫn `release`. Khôi phục code rồi đổi `opt-level = 3` thành `opt-level = 4`. Cargo truyền giá trị này cho `rustc`, và compiler báo mức tối ưu hợp lệ là `0` đến `3`, `s` hoặc `z`.

## Liên hệ

- [[Knowledge/Rust/Cargo.toml|Cargo.toml]] chứa các bảng cấu hình profile.
- [[Knowledge/Bevy/dynamic_linking|dynamic_linking]] có thể giảm thời gian nối lại chương trình với Bevy. Profile chỉnh cách compiler tối ưu từng phần mã.
