---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Method

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Method là associated function có receiver `self`, `&self` hoặc `&mut self`. `&self` mượn để đọc; `&mut self` mượn độc quyền để sửa. Receiver `self` nhận ownership trừ khi type hỗ trợ copy.

## Điểm cần nhớ

Trước khi gọi method sửa dữ liệu, kiểm tra receiver cần `&mut self` hay không và binding có cho phép mượn sửa hay không. Method nhận `self` có thể chuyển ownership của instance.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Method đọc

```rust
fn main() {
    struct Score(i32);
    impl Score { fn value(&self) -> i32 { self.0 } }
    let score = Score(3);
    println!("{}", score.value());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `3`.

**Thử lỗi:** thay `score.value()` bằng `score.missing()`. Không có method missing.

## Ví dụ 2 — Method sửa

```rust
fn main() {
    struct Score(i32);
    impl Score { fn add(&mut self, n: i32) { self.0 += n; } }
    let mut score = Score(3);
    score.add(2);
    println!("{}", score.0);
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `let mut score = Score(3);` bằng `let score = Score(3);`. Không thể mượn mutable binding bất biến.

## Ví dụ 3 — Receiver sở hữu

```rust
fn main() {
    struct Name(String);
    impl Name { fn take(self) -> String { self.0 } }
    let name = Name(String::from("Co"));
    let text = name.take();
    println!("{text}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Co`.

**Thử lỗi:** thay `println!("{text}");` bằng `println!("{}", name.0);`. name đã chuyển vào method nhận self.

## Liên hệ

- [[Knowledge/Rust/Impl|Impl]]: giải thích nơi định nghĩa associated item hoặc triển khai trait; giúp hiểu cách dùng trong Method. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Borrowing|Borrowing]]: giải thích mượn dữ liệu thay vì chuyển ownership; giúp hiểu cách dùng trong Method. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Mutable reference|Mutable reference]]: giải thích quyền truy cập độc quyền qua `&mut`; giúp hiểu cách dùng trong Method. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. &self và &mut self khác nhau ở quyền truy cập nào?
2. Khi method nhận self, instance ban đầu có thể bị move không?
