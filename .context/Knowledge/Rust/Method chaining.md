---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Method chaining

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Method chaining là gọi tiếp method trên kết quả của một method khác. Thứ tự và type trả về quyết định chuỗi lời gọi có hợp lệ không. Quy tắc dự án cấm method chaining trong code; các ví dụ dưới đây tách từng bước để giữ cùng ý nghĩa.

## Điểm cần nhớ

Khi một method trả về giá trị mới, method tiếp theo nhận giá trị mới đó, không nhất thiết nhận biến ban đầu. Dự án cấm viết nối lời gọi; tách biến trung gian làm type và thứ tự rõ hơn.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Bỏ khoảng trắng rồi viết hoa

```rust
fn main() {
    let text = "  rust  ";
    let trimmed = text.trim();
    let upper = trimmed.to_uppercase();
    println!("{upper}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `RUST`.

**Thử lỗi:** thay `trimmed.to_uppercase()` bằng `trimmed.missing()`. Không tồn tại method missing cho &str.

## Ví dụ 2 — Tạo chuỗi rồi đếm byte

```rust
fn main() {
    let text = " hi ";
    let trimmed = text.trim();
    let owned = trimmed.to_string();
    println!("{}", owned.len());
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2`.

**Thử lỗi:** thay `owned.len()` bằng `owned.missing()`. String không có method missing.

## Ví dụ 3 — Biến đổi chuỗi

```rust
fn main() {
    let text = " hello ";
    let trimmed = text.trim();
    let upper = trimmed.to_uppercase();
    println!("{upper}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `HELLO`.

**Thử lỗi:** thay `let upper = trimmed.to_uppercase();` bằng `let upper: i32 = trimmed.to_uppercase();`. to_uppercase trả String, không phải i32.

## Liên hệ

- [[Knowledge/Rust/Method|Method]]: giải thích function có receiver; giúp hiểu cách dùng trong Method chaining. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Type|Type]]: giải thích type và các thao tác hợp lệ; giúp hiểu cách dùng trong Method chaining. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/String|String]]: giải thích chuỗi UTF-8 có ownership; giúp hiểu cách dùng trong Method chaining. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Kết quả trung gian ảnh hưởng method tiếp theo thế nào?
2. Vì sao các ví dụ tách lời gọi thành từng bước?
