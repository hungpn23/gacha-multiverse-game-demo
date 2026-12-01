---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# ChaCha8Rng

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`ChaCha8Rng` là bộ sinh số giả ngẫu nhiên có trạng thái từ thư viện `chacha20`. `seed_from_u64` khởi tạo từ một seed số nguyên; `random_range` của trait `RngExt` rút số trong khoảng. Cùng seed, phiên bản và cùng chuỗi lời gọi cho cùng kết quả. Game dùng một bộ sinh địa hình và các bộ riêng cho xe, tàu, gỗ, coin và rừng biên; tách bộ sinh giúp việc rút ở phần này không làm tiêu thụ trạng thái của bộ sinh khác. Hai seed được kết hợp bằng XOR không tự chứng minh chúng luôn duy nhất.

## Điều kiện chạy

Cần Rust edition 2024 và Cargo. Từ root tạo `tmp/review-rng/src` và `tmp/review-rng/Cargo.toml`:

```toml
[package]
name = "review-rng"
version = "0.1.0"
edition = "2024"

[dependencies]
chacha20 = { version = "=0.10.2", features = ["rng"] }
rand = { version = "=0.10.4", default-features = false, features = ["std"] }
```

Với từng ví dụ, chép code vào `tmp/review-rng/src/main.rs`, rồi chạy `cargo run --manifest-path tmp/review-rng/Cargo.toml` từ root. Mỗi ví dụ độc lập, chỉ in kết quả, không mở game; Cargo có thể cần tải dependency.

## Ví dụ 1 — Cùng seed, cùng lần rút

```rust
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};
fn main() {
    let mut first = ChaCha8Rng::seed_from_u64(42);
    let mut second = ChaCha8Rng::seed_from_u64(42);
    println!("{}", first.random_range(0..100) == second.random_range(0..100));
}
```

Kết quả dự kiến: `true`.

**Thử lỗi compiler:** Bỏ `SeedableRng` khỏi import: phương thức trait `seed_from_u64` không còn trong phạm vi.

## Ví dụ 2 — Tách hai bộ sinh

```rust
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};
fn main() {
    let mut terrain = ChaCha8Rng::seed_from_u64(42);
    let mut reference = ChaCha8Rng::seed_from_u64(42);
    let mut coins = ChaCha8Rng::seed_from_u64(99);
    let _ = coins.random_range(0..100);
    println!("{}", terrain.random_range(0..100) == reference.random_range(0..100));
}
```

Kết quả dự kiến: `true`.

**Thử lỗi compiler:** Bỏ `mut` khỏi terrain: rút số cần sửa trạng thái bộ sinh.

## Ví dụ 3 — Rút trong khoảng

```rust
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};
fn main() {
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let value = rng.random_range(0..100);
    println!("{}", (0..100).contains(&value));
}
```

Kết quả dự kiến: `true`.

**Thử lỗi compiler:** Bỏ `RngExt` khỏi import: phương thức `random_range` do trait này cung cấp không được tìm thấy.

## Kiểm tra và liên hệ

Đã biên dịch và chạy ba ví dụ với đúng phiên bản dependency nêu trên.

- [[Knowledge/Rust/Range|Range]] giải thích `0..100` không chứa 100.
- [[Knowledge/Rust/Bitwise XOR|Bitwise XOR]] giải thích phép kết hợp seed trong game.
- [[Codebase/Review theo task/09 - Sinh các hàng cỏ liên tục|Task 09]] giải thích bộ sinh địa hình thực tế.

## Tự kiểm tra

Nếu thêm một lần rút vào bộ sinh địa hình nhưng không đổi seed, bố cục các hàng tiếp theo có nhất thiết giống cũ không?
