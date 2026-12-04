---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
  - topic/ownership
---
# Drop

**Mức độ** — Chưa đánh giá.

## Định nghĩa

`Drop` là trait cho phép một kiểu viết phần dọn dẹp khi giá trị bị hủy. Rust tự thực hiện việc hủy khi một giá trị đang thuộc sở hữu đi ra khỏi phạm vi hủy của nó, hoặc khi một phép gán thay thế giá trị đã khởi tạo ở đích. Tài nguyên nào được trả phụ thuộc vào kiểu dữ liệu đang bị hủy. Hủy `Box<T>` dọn dữ liệu và vùng cấp phát của nó. Khi một biến `Mut<T>` của Bevy hết phạm vi sử dụng, world vẫn sở hữu component mà biến đó mượn.

Hàm `drop(value)` tiêu thụ giá trị để quá trình hủy xảy ra sớm. Trong `*player = Player::default()`, phép gán thay giá trị ở vị trí component. Kho của Bevy vẫn giữ vị trí lưu component.

## Ví dụ độc lập

`Marker` in tên khi bị hủy để quan sát thứ tự thay giá trị cũ. Thêm kiểu này vào một ví dụ riêng để tránh đụng tới `Player` của game.

Cần `rustc` hỗ trợ edition 2024. Từ root dự án, tạo `tmp/` nếu cần và lưu code vào `tmp/drop-value.rs`.

```rust
struct Marker(&'static str);

impl Drop for Marker {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let mut current = Marker("old");

    println!("before {}", current.0);
    current = Marker("new");
    println!("after {}", current.0);
}
```

Chạy `rustc --edition 2024 tmp/drop-value.rs -o tmp/drop-value && ./tmp/drop-value`. Kết quả theo thứ tự là `before old`, `drop old`, `after new`, `drop new`.

**Thử lỗi biên dịch.** Thêm `Drop::drop(&mut current);` cuối `main`. Compiler báo `E0040` vì Rust tự gọi hàm hủy của trait. `drop(current)` là hàm tiêu thụ giá trị và là cách gọi hợp lệ.

## Liên hệ

- [[Knowledge/Rust/Ownership|Ownership]] giải thích ai chịu trách nhiệm dọn giá trị.
- [[Knowledge/Rust/Box|Box]] là ví dụ hủy giá trị kéo theo trả vùng nhớ.
- [[Knowledge/Rust/Arc|Arc]] minh họa trường hợp hủy từng chủ sở hữu và dọn dữ liệu khi chủ sở hữu mạnh cuối cùng rời đi.

[Rust Reference về destructors](https://doc.rust-lang.org/reference/destructors.html)
