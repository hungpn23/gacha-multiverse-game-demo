---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Cargo dependencies

**Mức độ nắm:** Chưa đánh giá.

## Định nghĩa

Dependency là một package mà package hiện tại cần để biên dịch hoặc chạy. Khai báo dưới `[dependencies]` là thư viện game yêu cầu trực tiếp. Mỗi thư viện có thể kéo thêm dependency của riêng nó. `version = "=0.10.2"` chỉ chấp nhận đúng bản `0.10.2`. Với `version = "0.10.2"`, Cargo có thể chọn phiên bản từ `0.10.2` đến dưới `0.11.0`. [Cú pháp yêu cầu phiên bản](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#version-requirement-syntax)

## Ví dụ chạy riêng

Cần Cargo, Rust hỗ trợ edition 2024 và `chacha20` 0.10.2 từ cache hoặc mạng. Từ root repo, chạy `mkdir -p tmp/cargo-dependency-demo/src`. Tạo `tmp/cargo-dependency-demo/Cargo.toml` với cùng khai báo `chacha20` như game.

```toml
[package]
name = "cargo-dependency-demo"
version = "0.1.0"
edition = "2024"

[dependencies]
chacha20 = { version = "=0.10.2", features = ["rng"] }
```

Chép code vào `tmp/cargo-dependency-demo/src/main.rs`. Ví dụ chỉ dùng kiểu bộ sinh có trong game.

```rust
use chacha20::ChaCha8Rng;

fn main() {
    let _generator: Option<ChaCha8Rng> = None;

    println!("Dùng được ChaCha8Rng");
}
```

Chạy `cargo run --manifest-path tmp/cargo-dependency-demo/Cargo.toml`. Dòng kết quả dự kiến là `Dùng được ChaCha8Rng`. Chạy `cargo tree --manifest-path tmp/cargo-dependency-demo/Cargo.toml --depth 1` để xem bản `chacha20 v0.10.2` được chọn.

## Thử lỗi

Xóa dòng khai báo `chacha20` trong manifest rồi chạy lại. Compiler báo E0432 ở dòng `use` vì `chacha20` vắng mặt trong các dependency trực tiếp của chương trình. Khôi phục dòng đó rồi đổi version thành `"==0.10.2"` sẽ làm Cargo báo yêu cầu phiên bản sai cú pháp trước khi biên dịch.

## Liên hệ

- [[Knowledge/Rust/Cargo.toml|Cargo.toml]] là nơi khai báo yêu cầu.
- [[Knowledge/Rust/Cargo.lock|Cargo.lock]] lưu các phiên bản đã chọn khi giải các yêu cầu đó.
- [[Knowledge/Rust/Cargo features|Cargo features]] giải thích tùy chọn `features` trong khai báo này.
