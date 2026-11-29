---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Scope

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Scope là vùng chương trình nơi một tên có thể được truy cập. Một block trong `{}` mở scope lồng nhau; tên bên trong không dùng được sau block. Khi giá trị sở hữu tài nguyên ra khỏi scope, Rust gọi cơ chế dọn dẹp phù hợp.

## Điểm cần nhớ

Khi đọc code, tìm cặp ngoặc bao quanh khai báo để biết tên còn dùng được ở đâu. Scope của tên và thời điểm dùng cuối cùng của reference có liên hệ nhưng không phải lúc nào trùng nhau.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với từng ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Các ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ 1 — Scope lồng nhau

```rust
fn main() {
    let outer = 2;
    {
        let inner = 3;
        println!("{}", outer + inner);
    }
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `5`.

**Thử lỗi:** thay `println!("{}", outer + inner);` bằng `println!("{}", outer + missing);`. Tên missing không thuộc scope.

## Ví dụ 2 — Che trong block

```rust
fn main() {
    let score = 1;
    {
        let score = 2;
        println!("{score}");
    }
    println!("{score}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `2`, rồi `1`.

**Thử lỗi:** thay `println!("{score}"); }` bằng `println!("{missing}"); }`. Tên missing không tồn tại trong block.

## Ví dụ 3 — Giá trị trả từ block

```rust
fn main() {
    let result = {
        let bonus = 3;
        bonus + 1
    };
    println!("{result}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `4`.

**Thử lỗi:** thay `println!("{result}");` bằng `println!("{bonus}");`. bonus chỉ tồn tại bên trong block.

## Liên hệ

- [[Knowledge/Rust/Binding|Binding]]: giải thích tên gắn với giá trị và cách khai báo; giúp hiểu cách dùng trong Scope. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Expression|Expression]]: giải thích biểu thức tạo giá trị; giúp hiểu cách dùng trong Scope. Có thể đọc khi gặp phần liên quan.

## Tự kiểm tra

1. Tên khai báo trong block có được truy cập ở ngoài không?
2. Tại sao result vẫn có giá trị sau khi bonus ra khỏi scope?
