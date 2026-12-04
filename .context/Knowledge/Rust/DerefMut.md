---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
  - topic/ownership
---
# DerefMut

**Mức độ** — Chưa đánh giá.

## Định nghĩa

`DerefMut` mở đường truy cập có thể sửa tới kiểu đích đã khai báo trong `Deref`. Chữ ký là `fn deref_mut(&mut self) -> &mut Self::Target`. Trong phép gán `*wrapper = value` trên một kiểu bọc, Rust dùng quyền truy cập do `deref_mut` cấp để thay giá trị ở đích.

Với `Mut<T>` và `ResMut<T>` của Bevy 0.20.1, việc lấy quyền truy cập qua `deref_mut` đã đủ để đánh dấu dữ liệu thay đổi. Ví dụ dưới đây mô phỏng việc đánh dấu bằng một cờ `bool` thay cho tick của Bevy.

## Ví dụ độc lập

Cần `rustc` hỗ trợ edition 2024. Từ root dự án, tạo `tmp/` nếu cần và lưu code vào `tmp/deref-mut.rs`.

```rust
use std::ops::{Deref, DerefMut};

struct Tracked<'a> {
    value: &'a mut i32,
    changed: bool,
}

impl Deref for Tracked<'_> {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        self.value
    }
}

impl DerefMut for Tracked<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.changed = true;
        self.value
    }
}

fn main() {
    let mut stored_value = 7;

    {
        let mut player = Tracked {
            value: &mut stored_value,
            changed: false,
        };

        println!("value={}, changed={}", *player, player.changed);
        *player = 0;
        println!("value={}, changed={}", *player, player.changed);
    }

    assert_eq!(stored_value, 0);
}
```

Chạy `rustc --edition 2024 tmp/deref-mut.rs -o tmp/deref-mut && ./tmp/deref-mut`. Hai trạng thái được in là `value=7, changed=false` và `value=0, changed=true`.

**Thử lỗi biên dịch.** Bỏ `mut` trước `player`. Compiler báo `E0596` tại phép gán vì lời gọi `deref_mut` cần mượn chính biến `player` theo cách có thể sửa.

## Liên hệ

- [[Knowledge/Rust/Deref trait|Deref trait]] khai báo đích mà `DerefMut` cũng dùng.
- [[Knowledge/Rust/Mutable reference|Mutable reference]] giải thích quyền truy cập mà `deref_mut` trả về.
- [[Knowledge/Bevy/Mut|Mut]] dùng cơ chế này trong phép gán `*player = Player::default()`.

[Tài liệu chuẩn về DerefMut](https://doc.rust-lang.org/std/ops/trait.DerefMut.html)
