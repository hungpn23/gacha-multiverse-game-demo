---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# pub(super)

**Mức độ:** Chưa đánh giá.

## Phạm vi truy cập

`pub(super)` cho phép truy cập từ module cha trực tiếp của nơi khai báo và các module nằm dưới module cha đó. Ví dụ, `pub(super)` trong `scene::coins` giới hạn phạm vi ở `scene` và các module con của `scene`, kể cả `scene::generation`. Rust cũng kiểm tra quyền truy cập qua từng phần của đường dẫn đến hàm. [Rust Reference – Visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html#pubin-path-pubcrate-pubsuper-and-pubself)

- `fn` giới hạn quyền truy cập trong module khai báo và các module con của chính module đó.
- `pub(super) fn` mở phạm vi lên một cấp đến module cha.
- `pub(crate) fn` cho phép dùng trong crate, với điều kiện nơi gọi có đường dẫn truy cập được.

Dùng `pub(super)` khi các phần trong cùng một nhóm cần gọi nhau. Trong game, `scene::generation` gọi `scene::coins::spawn_coin` khi sinh hàng có coin đầu tiên. Ở chỗ khai báo hàm trong `coins`, `super` là `scene`.

## Ví dụ — Sinh coin từ module cùng cấp

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, chạy `mkdir -p tmp`, rồi chép cả đoạn dưới vào `tmp/pub-super.rs`. Ví dụ mô phỏng hai nơi gọi hàm bằng cách in chữ. Trong game, lời gọi thật tạo một coin trên một hàng. Ở đây `coins` được khai báo bằng `pub mod` để bài thử từ `main` kiểm tra riêng quyền của hàm.

```rust
mod scene {
    pub mod coins {
        pub(super) fn spawn_coin() {
            println!("Spawn coin");
        }
    }

    mod generation {
        pub(super) fn spawn_lane() {
            super::coins::spawn_coin();
        }
    }

    pub fn demo() {
        coins::spawn_coin();
        generation::spawn_lane();
    }
}

fn main() {
    scene::demo();
}
```

Chạy bằng `rustc --edition 2024 tmp/pub-super.rs -o tmp/pub-super && ./tmp/pub-super`. Kết quả là hai dòng `Spawn coin`, một từ module cha `scene` và một từ module cùng cấp `scene::generation`.

## Thử lỗi compiler

- Đổi `pub(super) fn spawn_coin` thành `fn spawn_coin`. Rust báo `E0603` ở cả hai lời gọi vì `scene` và `scene::generation` nằm ngoài `scene::coins`. Trả lại `pub(super)` trước khi thử trường hợp kế tiếp.
- Thêm `scene::coins::spawn_coin();` vào `main`. Rust báo `E0603` vì `main` nằm ở module gốc, bên ngoài nhánh `scene`. Giữ lời gọi đó và đổi riêng quyền của `spawn_coin` thành `pub(crate)` để thử trường hợp cả crate được phép gọi. Chương trình lúc này in ba dòng `Spawn coin`.

## Liên hệ

- [[Knowledge/Rust/Module|Module]] giải thích cách các module lồng nhau. Dựa vào cấu trúc đó để xác định module cha.
- [[Knowledge/Rust/Visibility|Visibility]] giải thích quyền mặc định và cách Rust kiểm tra các bước trong đường dẫn.
- [[Knowledge/Rust/pub(crate)|pub(crate)]] đối chiếu phạm vi toàn crate với phạm vi module cha.
- [[Knowledge/Rust/Module source files|Module source files]] minh họa cách đặt các module của ví dụ vào nhiều file.
