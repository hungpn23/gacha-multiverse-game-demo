---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
  - topic/ownership
---
# Deref trait

**Mức độ** — Chưa đánh giá.

## Định nghĩa

`Deref` mô tả cách một kiểu cho mượn dữ liệu mà nó dẫn tới. `type Target` chỉ kiểu dữ liệu đích. `fn deref(&self) -> &Self::Target` trả tham chiếu đọc tới đích, nên dữ liệu vẫn thuộc về chủ hiện tại.

Với một kiểu bọc tự định nghĩa, trong ngữ cảnh chỉ đọc, `*wrapper` có thể hiểu là `*Deref::deref(&wrapper)`. Lời gọi trả về tham chiếu. Dấu `*` ở ngoài chỉ vị trí được tham chiếu. Nếu dùng vị trí đó để lấy một `i32`, Rust sao chép số theo quy tắc `Copy`.

Tham chiếu `&T` có sẵn cú pháp `*reference`. Một kiểu bọc tham chiếu riêng có thể triển khai `Deref` để dùng cú pháp tương tự.

## Ví dụ độc lập

Ví dụ mô phỏng phần truy cập chỉ đọc của kiểu bọc trong Bevy. `ReadView` giữ tham chiếu đến một số đã có và không theo dõi thay đổi.

Cần `rustc` hỗ trợ edition 2024. Từ root dự án, tạo `tmp/` nếu cần và lưu code vào `tmp/deref-trait.rs`.

```rust
use std::ops::Deref;

struct ReadView<'a>(&'a i32);

impl Deref for ReadView<'_> {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

fn main() {
    let value = 7;
    let view = ReadView(&value);
    let location: &i32 = Deref::deref(&view);
    let copied: i32 = *view;

    assert!(std::ptr::eq(location, &value));
    println!("{copied}");
}
```

Chạy `rustc --edition 2024 tmp/deref-trait.rs -o tmp/deref-trait && ./tmp/deref-trait`. Chương trình xác nhận tham chiếu trả về đến đúng vị trí và in `7`.

**Thử lỗi biên dịch.** Xóa cả khối `impl Deref for ReadView<'_>` và hai dòng dùng `location`. Giữ `let copied: i32 = *view;`. Compiler báo `E0614` vì `ReadView` không còn hỗ trợ biểu thức dereference.

## Liên hệ

- [[Knowledge/Rust/Dereference|Dereference]] giải thích thao tác `*` trên tham chiếu có sẵn.
- [[Knowledge/Rust/Trait|Trait]] giải thích vai trò của phần triển khai cho từng kiểu.
- [[Knowledge/Rust/DerefMut|DerefMut]] thêm đường truy cập có thể sửa tới cùng kiểu đích.
- [[Knowledge/Rust/Deref coercion|Deref coercion]] giải thích cách Rust tìm đến đích khi hàm yêu cầu một kiểu tham chiếu cụ thể.

[Rust Reference về toán tử dereference](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-dereference-operator)
