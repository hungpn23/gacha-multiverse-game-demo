---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Heap

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Heap là vùng cấp phát động thường được dùng khi dữ liệu cần kích thước hoặc thời gian sống linh hoạt. Với String có nội dung, giá trị String quản lý bộ đệm được cấp phát; move String chuyển quyền quản lý, còn clone String tạo bản sao nội dung. Đây là mô hình học cơ bản, không suy ra mọi giá trị đều nằm ở một vùng bộ nhớ duy nhất.

## Điểm cần nhớ

String giữ thông tin quản lý vùng lưu trữ của nó; move chuyển quyền quản lý chứ không nhất thiết sao chép toàn bộ byte. Không mặc định stack và heap mô tả mọi chi tiết tối ưu hóa.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — String sở hữu

```rust
fn main() {
    let text = String::from("arena");
    println!("{text}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `arena`.

**Thử lỗi:** thêm `let other = text;` trước `println!`. String bị move sang other nên không thể dùng text để in.

## Ví dụ 2 — Mở rộng nội dung

```rust
fn main() {
    let mut text = String::from("a");
    text.push_str("b");
    println!("{text}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `ab`.

**Thử lỗi:** thay `let mut text = String::from("a");` bằng `let text = String::from("a");`. Thay đổi String cần quyền sửa; không phải lỗi do heap đầy.

## Ví dụ 3 — Move quyền quản lý

```rust
fn main() {
    let first = String::from("a");
    let second = first;
    println!("{second}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `a`.

**Thử lỗi:** thay `println!("{second}");` bằng `println!("{first}");`. first bị move và không còn quyền dùng String đã chuyển.

## Liên hệ

- [[Knowledge/Rust/String|String]]: giải thích chuỗi UTF-8 có ownership; giúp hiểu cách dùng trong Heap. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Ownership|Ownership]]: giải thích trách nhiệm quản lý giá trị; giúp hiểu cách dùng trong Heap. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Move|Move]]: giải thích chuyển ownership; giúp hiểu cách dùng trong Heap. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Move String có nhất thiết sao chép toàn bộ nội dung không?
2. Vì sao không nên khẳng định mọi giá trị chỉ nằm trên heap?
