---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Macro

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Macro nhận cú pháp đầu vào và mở rộng thành mã ở bước biên dịch; lời gọi như `println!` có dấu `!`. `println!` in ra stdout rồi xuống dòng; `format!` tạo String. Macro không đơn giản là function có dấu chấm than.

## Điểm cần nhớ

Trong lời gọi, phần trước dấu `!` là tên macro, phần trong ngoặc là đầu vào. `println!` và `format!` cùng hiểu format string nhưng khác ở việc in hay trả chuỗi.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — In giá trị

```rust
fn main() {
    let name = "Co";
    println!("Hello {name}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Hello Co`.

**Thử lỗi:** thay `println!("Hello {name}");` bằng `println!("Hello {}");`. Thiếu argument cho placeholder.

## Liên hệ

- [[Knowledge/Rust/Function|Function]]: giải thích tham số, lời gọi và kết quả hàm; giúp hiểu cách dùng trong Macro. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Trait|Trait]]: giải thích hợp đồng khả năng của type; giúp hiểu cách dùng trong Macro. Có thể đọc khi gặp phần liên quan.
