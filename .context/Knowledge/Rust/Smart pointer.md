---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
  - topic/ownership
---
# Smart pointer

**Mức độ** — Chưa đánh giá.

## Định nghĩa

Smart pointer là tên gọi cho kiểu có hành vi giống con trỏ và thêm một trách nhiệm, chẳng hạn sở hữu vùng nhớ, đếm số chủ sở hữu hoặc theo dõi cách truy cập dữ liệu. `Box<T>` sở hữu riêng một giá trị. `Arc<T>` cho nhiều chủ sở hữu dùng chung một giá trị. `Mut<T>` của Bevy giữ quyền mượn có thể sửa và đánh dấu thay đổi khi cấp quyền truy cập có thể sửa vào component.

Nhiều kiểu này triển khai `Deref` để mở đường tới dữ liệu. Việc dữ liệu nằm ở đâu và ai chịu trách nhiệm dọn nó phụ thuộc vào từng kiểu. Ví dụ một kiểu bọc tham chiếu có thể triển khai `Deref` mà không cần xin thêm vùng nhớ trên heap.

## Ví dụ độc lập

Bevy dùng `Arc<StrongHandle>` cho strong handle tạo từ `Assets::add`. Chương trình dưới đây thay metadata của Bevy bằng một số, rồi in số chủ sở hữu qua từng thao tác.

Cần `rustc` hỗ trợ edition 2024. Từ root dự án, tạo `tmp/` nếu cần và lưu code vào `tmp/smart-pointer.rs`.

```rust
use std::sync::Arc;

fn main() {
    let mesh_id = Arc::new(7_i32);
    println!("{}", Arc::strong_count(&mesh_id));

    let another_handle = Arc::clone(&mesh_id);
    println!("id={}, owners={}", *another_handle, Arc::strong_count(&mesh_id));

    drop(another_handle);
    println!("{}", Arc::strong_count(&mesh_id));
}
```

Chạy `rustc --edition 2024 tmp/smart-pointer.rs -o tmp/smart-pointer && ./tmp/smart-pointer`. Số chủ sở hữu lần lượt là `1`, `2`, `1`. Hai chủ sở hữu trong bước thứ hai cùng truy cập số `7`.

**Thử lỗi biên dịch.** Đổi `Arc::clone(&mesh_id)` thành `mesh_id`. Compiler báo `E0382` tại lần dùng tiếp theo của `mesh_id` vì quyền sở hữu đã được chuyển sang `another_handle`.

## Liên hệ

- [[Knowledge/Rust/Box|Box]] giải thích trường hợp một chủ sở hữu của vùng cấp phát.
- [[Knowledge/Rust/Arc|Arc]] giải thích quyền sở hữu chung và bộ đếm tham chiếu.
- [[Knowledge/Rust/Deref trait|Deref trait]] giải thích cách kiểu bọc cho phép truy cập dữ liệu.
- [[Knowledge/Bevy/Mut|Mut]] là ví dụ kiểu bọc quyền mượn có thể sửa từ Bevy.
