---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Attribute

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Attribute là metadata hoặc chỉ dẫn gắn với item, viết bằng `#[...]` cho item theo sau hoặc `#![...]` ở phạm vi bao quanh. `derive` là một dạng attribute yêu cầu compiler sinh implementation được hỗ trợ; không phải attribute nào cũng là derive.

## Điểm cần nhớ

Attribute được đặt ở item nó cấu hình; ví dụ `#[derive(Debug)]` đứng trước struct. `cfg` có thể loại item khỏi bản biên dịch, khác một điều kiện được kiểm tra lúc chạy.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Cho phép cảnh báo

```rust
fn main() {
    #[allow(dead_code)]
    struct Unused;
    println!("ok");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ok`.

**Thử lỗi:** thay `#[allow(dead_code)]` bằng `#[allow(]`. Cú pháp attribute không hợp lệ.

## Liên hệ

- [[Knowledge/Rust/derive|derive]]: giải thích sinh implementation của trait hỗ trợ; giúp hiểu cách dùng trong Attribute. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong Attribute. Có thể đọc khi gặp phần liên quan.
