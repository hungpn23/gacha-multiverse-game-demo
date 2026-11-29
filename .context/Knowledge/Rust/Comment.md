---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Comment

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Comment là nội dung giải thích trong source được compiler bỏ qua khi xử lý code thông thường. `//` mở comment một dòng; `/* ... */` bao comment nhiều dòng. Comment mô tả code nhưng không tự thay đổi hành vi chương trình.

## Điểm cần nhớ

Comment một dòng kết thúc khi xuống dòng; block comment cần được đóng bằng `*/`. Comment không phải cơ chế để bỏ qua kiểm tra các đoạn code còn nằm ngoài comment.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Một dòng

```rust
fn main() {
    // Tăng điểm khi chơi.
    let score = 3;
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `// Tăng điểm khi chơi.` bằng `/* Tăng điểm khi chơi.`. Block comment không được đóng bằng */ nên compiler báo lỗi cú pháp.

## Ví dụ 2 — Nhiều dòng

```rust
fn main() {
    /* Đây là
       điểm ban đầu. */
    let score = 1;
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `1`.

**Thử lỗi:** thay `   điểm ban đầu. */` bằng `   điểm ban đầu.`. Block comment không được đóng.

## Ví dụ 3 — Tạm ẩn dòng code

```rust
fn main() {
    let score = 3;
    // println!("chua in");
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `// println!("chua in");` bằng `/* println!("chua in");`. Đổi sang block comment mà không đóng sẽ làm compiler báo lỗi.

## Liên hệ

- [[Knowledge/Rust/Statement|Statement]]: giải thích statement và dấu chấm phẩy; giúp hiểu cách dùng trong Comment. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Function|Function]]: giải thích tham số, lời gọi và kết quả hàm; giúp hiểu cách dùng trong Comment. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Compiler xử lý comment thông thường ra sao?
2. Vì sao nên giải thích lý do thay vì lặp lại code trong comment?
