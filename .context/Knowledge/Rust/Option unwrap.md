---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Option::unwrap

**Mức độ** — Chưa đánh giá.

## Định nghĩa

Với `Option<T>`, `.unwrap()` lấy giá trị kiểu `T` từ `Some(value)`. Gọi `.unwrap()` trên `None` gây lỗi khi chạy. Dùng cách này khi đã bảo đảm giá trị đang là `Some`. Khi `None` là trường hợp bình thường cần xử lý, `if let` hoặc `match` cho phép kiểm tra và lấy giá trị trong cùng một nhánh.

## Ví dụ — Lấy hướng di chuyển

Ví dụ giản lược bước đọc phím trong `src/player.rs`. Số `1` đại diện cho một hướng và thay cho dữ liệu hướng của game. `is_some()` kiểm tra xem `input` có chứa hướng hay không. Khi kiểm tra thành công, `.unwrap()` lấy chính giá trị vừa kiểm tra.

```rust
fn main() {
    let input: Option<i32> = Some(1);

    if input.is_some() {
        let direction = input.unwrap();

        println!("Hướng {direction}");
    } else {
        println!("Không có lệnh");
    }
}
```

Chương trình in `Hướng 1`. Đổi `Some(1)` thành `None` thì in `Không có lệnh`.

## Chạy ví dụ

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu cần và chép ví dụ vào `tmp/option-unwrap.rs`. Chạy lệnh sau.

```sh
rustc --edition 2024 tmp/option-unwrap.rs -o tmp/option-unwrap && ./tmp/option-unwrap
```

## Thử sửa ví dụ

- Đổi dòng khai báo thành `let direction: Option<i32> = input.unwrap();`. Compiler báo kiểu không khớp vì kết quả của `.unwrap()` là `i32`.
- Đổi `Some(1)` thành `None` và chuyển dòng `let direction = input.unwrap();` lên trước `if`. Chương trình biên dịch được rồi dừng ở `.unwrap()` khi chạy.

## Liên hệ

- [[Knowledge/Rust/Option|Option]] giải thích hai trường hợp `Some` và `None` mà phương thức này xử lý.
- [[Knowledge/Rust/if let|if let]] kiểm tra `Some` và lấy giá trị bên trong ngay trong nhánh thành công.
- [[Knowledge/Rust/match|match]] cho phép viết nhánh riêng cho `Some` và `None`.
