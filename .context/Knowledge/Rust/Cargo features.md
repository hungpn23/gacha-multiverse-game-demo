---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Cargo features

**Mức độ nắm:** Chưa đánh giá.

## Định nghĩa

Feature là tùy chọn do một package đặt tên. Bật feature có thể đưa thêm mã hoặc thư viện vào bản biên dịch. `features = ["rng"]` yêu cầu `chacha20` cung cấp bộ sinh như `ChaCha8Rng`. `features = ["std"]` bật phần hỗ trợ thư viện chuẩn của `rand`. `default-features = false` bỏ yêu cầu bật tập mặc định ở dòng khai báo đó. Khi nhiều dependency dùng chung một phiên bản thư viện, Cargo có thể gộp feature chúng yêu cầu. [Cargo Features](https://doc.rust-lang.org/cargo/reference/features.html#dependency-features)

## Ví dụ chạy riêng

Cần Cargo, Rust hỗ trợ edition 2024 và các thư viện dưới đây từ cache hoặc mạng. Từ root repo, chạy `mkdir -p tmp/cargo-features-demo/src`. Tạo `tmp/cargo-features-demo/Cargo.toml` với các feature giống game.

```toml
[package]
name = "cargo-features-demo"
version = "0.1.0"
edition = "2024"

[dependencies]
chacha20 = { version = "=0.10.2", features = ["rng"] }
rand = { version = "=0.10.4", default-features = false, features = ["std"] }
```

Chép chương trình rút một số như bước sinh địa hình vào `tmp/cargo-features-demo/src/main.rs`.

```rust
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

fn main() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let roll = rng.random_range(0..100);

    println!("{}", (0..100).contains(&roll));
}
```

Chạy `cargo run --manifest-path tmp/cargo-features-demo/Cargo.toml` từ root. Dòng kết quả dự kiến là `true`.

## Thử lỗi

Chỉ xóa `, features = ["rng"]` khỏi dòng `chacha20` rồi chạy lại. Compiler báo E0432 vì feature `rng` đang tắt nên `chacha20` không cung cấp `ChaCha8Rng` ở vị trí được import.

## Liên hệ

- [[Knowledge/Rust/ChaCha8Rng#Định nghĩa|ChaCha8Rng]] giải thích seed và cách game rút số qua `rand`.
- [[Knowledge/Bevy/dynamic_linking|dynamic_linking]] là một feature của riêng Bevy, chọn cách liên kết khi build.
