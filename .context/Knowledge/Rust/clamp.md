---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# clamp

**Mức độ:** Chưa đánh giá.

`clamp(min, max)` trả về giá trị bị giữ trong khoảng từ `min` đến `max`, bao gồm hai đầu mút: dưới min thì trả min, trên max thì trả max, còn ở giữa thì giữ nguyên. Với `f32`, thứ tự giới hạn phải hợp lệ và các giới hạn không được là NaN; giới hạn không hợp lệ gây lỗi lúc chạy.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với mỗi ví dụ độc lập, chép code vào `tmp/clamp-example.rs` rồi chạy lệnh bên dưới.

## Ví dụ 1 — Trong khoảng

```rust
fn main() {
    let value: f32 = 0.5;
    let result = value.clamp(-1.0, 1.0);
    println!("{result}");
}
```

Chạy: `rustc --edition 2024 tmp/clamp-example.rs -o tmp/clamp-example && ./tmp/clamp-example`. Kết quả: `0.5` vì giá trị đã nằm trong khoảng.

**Thử lỗi compiler:** thay `-1.0` bằng `"-1"`; giới hạn không cùng kiểu số.

## Ví dụ 2 — Vượt giới hạn trên

```rust
fn main() {
    let value: f32 = 1.5;
    let result = value.clamp(-1.0, 1.0);
    println!("{result}");
}
```

Chạy: `rustc --edition 2024 tmp/clamp-example.rs -o tmp/clamp-example && ./tmp/clamp-example`. Kết quả: `1`.

**Thử lỗi compiler:** đổi `value.clamp` thành `value.missing`; không có phương thức đó.

## Ví dụ 3 — Vượt giới hạn dưới

```rust
fn main() {
    let value: f32 = -1.5;
    let result = value.clamp(-1.0, 1.0);
    println!("{result}");
}
```

Chạy: `rustc --edition 2024 tmp/clamp-example.rs -o tmp/clamp-example && ./tmp/clamp-example`. Kết quả: `-1`.

**Thử lỗi compiler:** thay `1.0` bằng `"1"`; đối số không đúng kiểu. Đổi thứ tự thành `clamp(1.0, -1.0)` có thể biên dịch nhưng gây panic lúc chạy; compiler không tự bắt giá trị giới hạn sai.

## Kiểm tra và liên hệ

Đã biên dịch và chạy ba ví dụ bằng `rustc`; kết quả đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/clamp-example.rs`; ví dụ đảo giới hạn chưa được chạy.

- [[Knowledge/Rust/f32|f32]]: kiểu số được dùng trong ví dụ.
- [[Knowledge/Game-Development/Radian|Radian]]: một góc có thể được giới hạn trước khi dùng để quay.

## Tự kiểm tra

1. `2.0` bị giới hạn trong `[-1.0, 1.0]` sẽ thành bao nhiêu?
2. Giới hạn bị đảo thứ tự gây lỗi lúc biên dịch hay lúc chạy?
