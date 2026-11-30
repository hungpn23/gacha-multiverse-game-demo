---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Move

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Move chuyển ownership của giá trị không tự Copy sang binding hoặc hàm khác. Sau khi move, không thể dùng lại giá trị cũ trừ khi được gán một giá trị mới. Với giá trị Copy, phép gán thông thường sao chép thay vì làm biến cũ mất hiệu lực.

## Điểm cần nhớ

Trong ví dụ với String, gán cho binding mới chuyển trách nhiệm quản lý tài nguyên. Khi chỉ muốn đọc mà không chuyển, xem borrowing; khi thực sự cần một bản sao độc lập, xem clone.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Chuyển binding

```rust
fn main() {
    let first = String::from("arena");
    let second = first;
    println!("{second}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `arena`.

**Thử lỗi:** thay `println!("{second}");` bằng `println!("{first}");`. first đã chuyển ownership sang second.

## Liên hệ

- [[Knowledge/Rust/Ownership|Ownership]]: giải thích trách nhiệm quản lý giá trị; giúp hiểu cách dùng trong Move. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Copy|Copy]]: giải thích sao chép ngầm của type phù hợp; giúp hiểu cách dùng trong Move. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Clone|Clone]]: giải thích tạo bản sao tường minh; giúp hiểu cách dùng trong Move. Có thể đọc khi gặp phần liên quan.
