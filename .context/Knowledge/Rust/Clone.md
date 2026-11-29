---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Clone

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`Clone` là trait cung cấp thao tác tạo bản sao tường minh bằng `.clone()`. Với `String`, bản sao có dữ liệu riêng có thể chỉnh độc lập. Chi phí và tính chia sẻ của clone phụ thuộc type; không mặc định mọi clone đều sao chép sâu toàn bộ dữ liệu.

## Điểm cần nhớ

Clone là lời gọi tường minh; nó có thể tốn công hoặc tăng bộ đếm chia sẻ tùy type. Chỉ với String ở ví dụ này mới kết luận rõ dữ liệu chuỗi của hai giá trị là độc lập.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Sao chép String

```rust
fn main() {
    let first = String::from("a");
    let second = first.clone();
    println!("{first} {second}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `a a`.

**Thử lỗi:** thay `let second = first.clone();` bằng `let second = first;`. String bị move, first không dùng được tiếp.

## Ví dụ 2 — Sửa bản sao

```rust
fn main() {
    let first = String::from("a");
    let mut second = first.clone();
    second.push_str("b");
    println!("{first} {second}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `a ab`.

**Thử lỗi:** thay `let mut second = first.clone();` bằng `let second = first.clone();`. push_str cần binding mutable.

## Ví dụ 3 — Sao chép tuple chứa chuỗi

```rust
fn main() {
    let first = (String::from("Co"), 3);
    let mut second = first.clone();
    second.0.push_str("!");
    println!("{} {} {}", first.0, second.0, second.1);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co Co! 3`. Chuỗi trong tuple sao chép được sửa độc lập với chuỗi ban đầu.

**Thử lỗi:** thay `let mut second = first.clone();` bằng `let mut second = first;`. Compiler báo `first` đã bị move nên không thể in sau đó.

## Liên hệ

- [[Knowledge/Rust/Copy|Copy]]: giải thích sao chép ngầm của type phù hợp; giúp hiểu cách dùng trong Clone. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Move|Move]]: giải thích chuyển ownership; giúp hiểu cách dùng trong Clone. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong Clone. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Clone của String có độc lập khi sửa không?
2. Có phải clone của mọi type đều deep-copy không?
