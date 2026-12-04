---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
  - topic/ownership
---
# Box

**Mức độ** — Chưa đánh giá.

## Định nghĩa

`Box<T>` sở hữu riêng một giá trị `T`. Với dữ liệu có kích thước khác 0 như `i32`, `Box::new(value)` đưa giá trị vào vùng được cấp phát trên heap. Biến `Box` quản lý vùng đó. Chuyển quyền sở hữu một `Box` sang biến khác giữ nguyên vùng cấp phát. Khi `Box` bị hủy, nó dọn giá trị bên trong và trả vùng cấp phát.

`Box<T>` cho phép đọc hoặc ghi vào đích qua `*`. Rust có hỗ trợ riêng để lấy giá trị ra khỏi một `Box` đang sở hữu. Kiểu bọc một tham chiếu như `Mut<T>` của Bevy cấp quyền truy cập vào dữ liệu đang thuộc về world.

## Ví dụ độc lập

`player.rs` không cần `Box` cho các dòng reset. Ví dụ tạo một giá trị sở hữu riêng để phân biệt vùng heap của `Box` với dữ liệu mà `Mut<T>` chỉ mượn.

Cần `rustc` hỗ trợ edition 2024. Từ root dự án, tạo `tmp/` nếu cần và lưu code vào `tmp/box-owner.rs`.

```rust
fn main() {
    let owner = Box::new(7_i32);

    println!("before: {:p}", &*owner);

    let mut next_owner = owner;

    *next_owner = 0;
    println!("after:  {:p}, value={}", &*next_owner, *next_owner);
}
```

Chạy `rustc --edition 2024 tmp/box-owner.rs -o tmp/box-owner && ./tmp/box-owner`. Hai địa chỉ đích giống nhau trong cùng lần chạy. `value` cuối cùng là `0`.

**Thử lỗi biên dịch.** Thêm `println!("{}", *owner);` sau `let mut next_owner = owner;`. Compiler báo `E0382` vì `owner` đã chuyển quyền sở hữu sang `next_owner`.

## Liên hệ

- [[Knowledge/Rust/Heap|Heap]] giải thích vùng cấp phát mà `Box` quản lý.
- [[Knowledge/Rust/Move|Move]] giải thích việc chuyển giá trị `Box` sang binding khác.
- [[Knowledge/Rust/Drop|Drop]] giải thích việc dọn giá trị khi chủ sở hữu hết scope.
- [[Knowledge/Bevy/Mut|Mut]] giúp đối chiếu quyền truy cập mượn với quyền sở hữu của `Box`.

[Tài liệu chuẩn về Box](https://doc.rust-lang.org/std/boxed/index.html)
