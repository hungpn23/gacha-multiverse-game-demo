---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Debug

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`Debug` là trait dùng để biểu diễn dữ liệu phục vụ debug. Format specifier `{:?}` yêu cầu type triển khai Debug; nhiều struct có thể dùng `#[derive(Debug)]` nếu các field đáp ứng điều kiện. Debug không phải mặc định là định dạng trình bày cho người dùng cuối.

## Điểm cần nhớ

Debug được thiết kế để hỗ trợ quan sát cấu trúc dữ liệu khi phát triển; output không nên được xem là contract ổn định cho người dùng. `#[derive(Debug)]` có thể tự sinh implementation phù hợp.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — In tuple

```rust
fn main() {
    let value = (1, 2);
    println!("{value:?}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `(1, 2)`.

**Thử lỗi:** thay `{value:?}` bằng `{value}`. Tuple không triển khai Display được yêu cầu bởi {}.

## Liên hệ

- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong Debug. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/derive|derive]]: giải thích sinh implementation của trait hỗ trợ; giúp hiểu cách dùng trong Debug. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Format string|Format string]]: giải thích placeholder trong định dạng; giúp hiểu cách dùng trong Debug. Có thể đọc khi gặp phần liên quan.
