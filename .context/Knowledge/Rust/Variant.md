---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Variant

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

Variant là một trường hợp được khai báo trong enum; nó có thể không mang dữ liệu hoặc mang dữ liệu theo kiểu xác định. Đường dẫn `Enum::Variant` tạo hoặc tham chiếu variant theo ngữ cảnh; match giúp xử lý các trường hợp.

## Điểm cần nhớ

Enum name là type; variant là trường hợp cụ thể thuộc type đó. Dữ liệu đi kèm variant có thể được tách ra qua pattern phù hợp.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Không dữ liệu

```rust
fn main() {
    #[derive(Debug)]
    enum State { Ready, Done }
    let state = State::Ready;
    println!("{state:?}");
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `Ready`.

**Thử lỗi:** thay `State::Ready` bằng `State::Missing`. State không có variant Missing.
