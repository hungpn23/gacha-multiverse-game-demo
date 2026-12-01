---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# as

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`as` chuyển một giá trị giữa các kiểu được phép, ví dụ số nguyên sang số thực. Đây không phải phép kiểm tra dữ liệu luôn an toàn: float sang integer cắt phần lẻ, còn số nguyên âm sang unsigned có thể cho giá trị rất lớn. Game chuyển ô sang `f32` khi tạo vị trí và chuyển score sang `u32` dựa trên bất biến score không âm.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Ô sang vị trí

```rust
fn main() {
    let row: i32 = -4;
    let z = row as f32;
    println!("{z}");
}
```

Kết quả dự kiến: `-4`.

**Thử lỗi compiler:** Thay `f32` bằng tên kiểu không tồn tại: compiler không tìm thấy kiểu.

## Ví dụ 2 — Phần lẻ bị cắt

```rust
fn main() {
    let x = 1.9_f32;
    println!("{}", x as i32);
}
```

Kết quả dự kiến: `1`.

**Thử lỗi compiler:** Thay `x` bằng chuỗi `"1.9"`: không thể cast chuỗi thành i32 bằng as.

## Ví dụ 3 — Số âm sang unsigned

```rust
fn main() {
    let n = -1_i32;
    println!("{}", n as u32);
}
```

Kết quả dự kiến: `4294967295`.

**Thử lỗi compiler:** Thay giá trị bằng `"-1"`: không thể cast &str sang u32 bằng as.

## Liên hệ

- [[Knowledge/Rust/i32|i32]] và [[Knowledge/Rust/f32|f32]] giải thích hai kiểu thường gặp.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

So sánh `1.9_f32 as i32` với `1.9_f32.round() as i32`.
