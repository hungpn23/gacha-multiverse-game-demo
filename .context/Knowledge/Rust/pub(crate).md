---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# pub(crate)

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`pub(crate)` là một cách chỉ định phạm vi truy cập: item được phép truy cập trong crate hiện tại, nhưng không được truy cập trực tiếp từ crate khác. Crate là một đơn vị biên dịch của Rust; thư viện và chương trình thực thi trong cùng một Cargo package vẫn là các crate riêng biệt.

Quyền truy cập của item không tự mở các module chứa nó: từ nơi gọi, đường dẫn đến item cũng phải truy cập được. Các field của struct có phạm vi truy cập riêng.

- Không ghi `pub`: item mặc định private đối với module khai báo và các module con của nó.
- `pub(crate)`: cho phép truy cập trong crate hiện tại, nếu đường dẫn cũng truy cập được.
- `pub`: cho phép truy cập rộng hơn, kể cả từ crate khác nếu đường dẫn công khai có thể truy cập được.

Dùng `pub(crate)` khi cần chia sẻ chức năng giữa các module trong cùng crate mà không đưa nó vào giao diện công khai cho crate khác.

## Điều kiện chạy

Cần cài `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, chạy `mkdir -p tmp`. Mỗi ví dụ độc lập: copy toàn bộ code của một ví dụ vào `tmp/pub-crate.rs`, rồi chạy lệnh ngay bên dưới ví dụ đó. Lệnh chỉ chạy chương trình nếu biên dịch thành công.

## Ví dụ 1 — Gọi từ module cha

```rust
mod greeting {
    pub(crate) fn hello() {
        println!("Xin chao");
    }
}

fn main() {
    greeting::hello();
}
```

Chạy: `rustc --edition 2024 tmp/pub-crate.rs -o tmp/pub-crate && ./tmp/pub-crate`.

Kết quả dự kiến: `Xin chao`. Hàm được phép truy cập từ module gốc của cùng crate.

**Thử lỗi compiler:** đổi `pub(crate) fn hello` thành `fn hello`. Lời gọi từ module cha sẽ bị từ chối vì hàm private với module đó.

## Ví dụ 2 — Chia sẻ giữa các module

```rust
mod score {
    pub(crate) fn points() -> i32 {
        10
    }
}

mod display {
    pub(crate) fn show() {
        println!("{}", crate::score::points());
    }
}

fn main() {
    display::show();
}
```

Chạy: `rustc --edition 2024 tmp/pub-crate.rs -o tmp/pub-crate && ./tmp/pub-crate`.

Kết quả dự kiến: `10`. `display` có thể gọi hàm trong `score` vì cả hai thuộc cùng crate; `crate::` bắt đầu đường dẫn từ gốc crate hiện tại.

**Thử lỗi compiler:** đổi `pub(crate) fn points` thành `fn points`. Module `display` không được truy cập hàm private của module `score`.

## Ví dụ 3 — Module ở giữa cũng cần truy cập được

```rust
mod game {
    pub(crate) mod rules {
        pub(crate) fn max_players() -> u32 {
            4
        }
    }
}

mod lobby {
    pub(crate) fn show_limit() {
        println!("{}", crate::game::rules::max_players());
    }
}

fn main() {
    lobby::show_limit();
}
```

Chạy: `rustc --edition 2024 tmp/pub-crate.rs -o tmp/pub-crate && ./tmp/pub-crate`.

Kết quả dự kiến: `4`. `rules` và `max_players` đều có thể truy cập từ `lobby`; `game` nằm ngay dưới module gốc nên cũng truy cập được từ module con `lobby`.

**Thử lỗi compiler:** đổi `pub(crate) mod rules` thành `mod rules`. Dù `max_players` vẫn là `pub(crate)`, `lobby` không truy cập được module trung gian `rules`.

## Kiểm tra ranh giới giữa các crate

Các ví dụ trên chạy trong một crate. Với thư viện được khai báo trong `src/lib.rs` và chương trình trong `src/main.rs` của cùng package, hai file là gốc của hai crate khác nhau. Vì vậy, chương trình không thể gọi trực tiếp item `pub(crate)` của thư viện; muốn cung cấp cho chương trình thì cần một đường dẫn công khai phù hợp hoặc một hàm public làm giao diện. Không thể dùng `pub use` để xuất trực tiếp item `pub(crate)` ra ngoài crate.

## Liên hệ

- [[Knowledge/Rust/Visibility|Visibility]]: giải thích quy tắc truy cập và tính độc lập của field; nên đọc để hiểu ranh giới của `pub(crate)`.
- [[Knowledge/Rust/Module|Module]]: giải thích cách tổ chức item; cần để xác định nơi khai báo và nơi gọi.
- [[Knowledge/Rust/Path|Path]]: giải thích đường dẫn, hữu ích khi xét các module trung gian.

## Tự kiểm tra

1. Một hàm `pub(crate)` có thể được gọi trực tiếp từ thư viện khác không? Tại sao?
2. Nếu hàm là `pub(crate)` nhưng module trung gian private với nơi gọi, lời gọi có biên dịch được không?
3. Sửa ví dụ 2 để `display` không thể gọi `points`, rồi dự đoán và kiểm tra lỗi compiler.
