---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# dynamic_linking

**Mức độ nắm:** Chưa đánh giá.

## Định nghĩa

`dynamic_linking` là feature của Bevy. Trên macOS, Bevy 0.20.1 được build thành thư viện động `libbevy_dylib.dylib` để chương trình nạp khi chạy. Khi chỉ sửa code game, file thư viện động đã build có thể được dùng lại, giúp giảm thời gian nối Bevy vào chương trình ở các lần build tiếp theo. Game bật feature ngay ở dòng khai báo `bevy` nên một bản build với `--release` cũng yêu cầu feature đó. [Hướng dẫn liên kết động của Bevy](https://bevy.org/learn/quick-start/getting-started/setup/#dynamic-linking)

## Ví dụ chạy riêng

Cần Cargo, Rust 1.97.1 trở lên và Bevy 0.20.1 từ cache hoặc mạng. Từ root repo, chạy `mkdir -p tmp/bevy-dynamic-demo/src`. Tạo `tmp/bevy-dynamic-demo/Cargo.toml` với khai báo Bevy và cấu hình `dev` như game.

```toml
[package]
name = "bevy-dynamic-demo"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }

[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

Chép đoạn sau vào `tmp/bevy-dynamic-demo/src/main.rs`. Ví dụ tạo ứng dụng Bevy như đầu hàm `main` của game, rồi in kết quả ra terminal trước bước mở cửa sổ.

```rust
use bevy::prelude::App;

fn main() {
    let _app = App::new();

    println!("Bevy đã được nạp");
}
```

Từ root, chạy `cp Cargo.lock tmp/bevy-dynamic-demo/Cargo.lock` để dùng các phiên bản dependency đã chốt, rồi chạy `cargo run --manifest-path tmp/bevy-dynamic-demo/Cargo.toml --target-dir target`. Kết quả dự kiến là `Bevy đã được nạp`. Trên macOS có công cụ `otool`, `otool -L target/debug/bevy-dynamic-demo` liệt kê `libbevy_dylib.dylib` trong các thư viện được liên kết.

## Thử lỗi

Đổi `App::new()` thành `App::new(1)`. Compiler báo E0061 vì hàm này không nhận đối số. Nếu chỉ bỏ `, features = ["dynamic_linking"]` trong ví dụ, code vẫn có thể build. Cargo sẽ dùng cách liên kết mặc định của Bevy thay vì yêu cầu `bevy_dylib`.

## Liên hệ

- [[Knowledge/Rust/Cargo features|Cargo features]] giải thích cách bật feature của thư viện trong manifest.
- [[Knowledge/Rust/Cargo profiles|Cargo profiles]] giải thích các bảng `dev` trong ví dụ.
- [[Maps/Bevy foundations|Kiến thức nền Bevy]] mô tả vai trò của `App` trong game.
