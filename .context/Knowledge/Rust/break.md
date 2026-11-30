---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# break

**Mức độ:** Chưa đánh giá.

## Định nghĩa và cách hiểu

`break` kết thúc vòng lặp gần nhất; các statement sau break trong cùng lần lặp không được thực hiện. Nó không thoát khỏi toàn bộ function. Vòng lặp lồng nhau có thể dùng label để chỉ rõ vòng cần thoát.

## Điểm cần nhớ

`break` trong vòng lặp lồng nhau mặc định tác động vòng gần nhất. Trong `loop`, `break value` còn có thể cung cấp giá trị cho expression của loop.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy toàn bộ code vào `tmp/rust-knowledge.rs`, sau đó chạy lệnh của ví dụ. Ví dụ độc lập, chỉ dùng thư viện chuẩn; `&&` giúp chương trình chỉ chạy nếu biên dịch thành công.

## Ví dụ — Dừng khi gặp giá trị

```rust
fn main() {
    for value in [1, 2, 3] {
        if value == 2 { break; }
        println!("{value}");
    }
}
```

Chạy: `rustc --edition 2024 tmp/rust-knowledge.rs -o tmp/rust-knowledge && ./tmp/rust-knowledge`.

Kết quả dự kiến: `1`.

**Thử lỗi:** thay `if value == 2` bằng `if value`. Điều kiện if phải là bool.

## Liên hệ

- [[Knowledge/Rust/for|for]]: giải thích duyệt phần tử; giúp hiểu cách dùng trong break. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/if|if]]: giải thích điều kiện và giá trị các nhánh; giúp hiểu cách dùng trong break. Có thể đọc khi gặp phần liên quan.
- [[Knowledge/Rust/Expression|Expression]]: giải thích biểu thức tạo giá trị; giúp hiểu cách dùng trong break. Có thể đọc khi gặp phần liên quan.
