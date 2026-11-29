---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Destructuring

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Destructuring dùng pattern để tách dữ liệu thành các binding. Với tuple, pattern phải phù hợp số lượng và cấu trúc phần tử. Di chuyển hay mượn phần tử khi tách vẫn tuân theo ownership của type tương ứng.

## Điểm cần nhớ

Pattern là cấu trúc ở bên trái `let`. Khi tách giá trị sở hữu, các field không Copy có thể bị chuyển; nếu chỉ muốn đọc, cân nhắc mượn trong pattern hoặc mượn giá trị trước.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Tách tuple

```rust
fn main() {
    let pair = ("Co", 3);
    let (name, score) = pair;
    println!("{name} {score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co 3`.

**Thử lỗi:** thay `let (name, score) = pair;` bằng `let (name, score, extra) = pair;`. Pattern ba phần tử không khớp tuple hai phần tử.

## Ví dụ 2 — Bỏ qua phần tử

```rust
fn main() {
    let pair = (3, 5);
    let (_, second) = pair;
    println!("{second}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `let (_, second) = pair;` bằng `let (_, second, _) = pair;`. Số phần tử trong pattern không khớp.

## Ví dụ 3 — Tách struct

```rust
fn main() {
    struct Point { x: i32, y: i32 }
    let point = Point { x: 2, y: 4 };
    let Point { x, y } = point;
    println!("{x} {y}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2 4`.

**Thử lỗi:** thay `let Point { x, y } = point;` bằng `let Point { x, z } = point;`. Point không có field z và pattern thiếu y.

## Liên hệ

- [[Knowledge/Rust/Tuple|Tuple]]: giải thích nhóm giá trị theo vị trí; giúp hiểu cách dùng trong Destructuring. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Struct|Struct]]: giải thích type tùy chỉnh với các field; giúp hiểu cách dùng trong Destructuring. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Move|Move]]: giải thích chuyển ownership; giúp hiểu cách dùng trong Destructuring. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Pattern phải khớp tuple ra sao?
2. Dấu gạch dưới làm gì trong ví dụ 2?
