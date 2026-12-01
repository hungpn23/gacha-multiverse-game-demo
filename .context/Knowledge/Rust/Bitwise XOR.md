---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Bitwise XOR

**Mức độ:** Chưa đánh giá.

## Định nghĩa

XOR bit dùng toán tử `^`: hai bit giống nhau cho 0, khác nhau cho 1. Game kết hợp seed, hàng đã đổi sang `u64` và số 14/15/17/90 để tạo seed riêng cho tàu, gỗ, coin và rừng biên; điều này tách các bộ sinh nhưng riêng XOR không chứng minh mọi seed kết hợp là duy nhất. Đây không phải phép lũy thừa.

## Điều kiện chạy

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`; với từng ví dụ, chép toàn bộ code vào `tmp/review-knowledge.rs`, rồi chạy `rustc --edition 2024 tmp/review-knowledge.rs -o tmp/review-knowledge && ./tmp/review-knowledge`. Mỗi ví dụ là một chương trình độc lập, giản lược từ ý tưởng trong game và không cần Bevy.

## Ví dụ 1 — Hai số

```rust
fn main() {
    let seed = 5_u64 ^ 3_u64;
    println!("{seed}");
}
```

Kết quả dự kiến: `6`.

**Thử lỗi compiler:** Thay một toán hạng bằng chuỗi: XOR bit không áp dụng cho &str.

## Ví dụ 2 — Kết hợp lại

```rust
fn main() {
    let seed = 5_u64;
    let restored = (seed ^ 3) ^ 3;
    println!("{restored}");
}
```

Kết quả dự kiến: `5`.

**Thử lỗi compiler:** Thay 3 bằng số thực 3.0: XOR không áp dụng cho float.

## Ví dụ 3 — Seed theo hàng

```rust
fn main() {
    let seed = 10_u64;
    let row = 2_u64;
    let coin_seed = seed ^ row ^ 17;
    println!("{coin_seed}");
}
```

Kết quả dự kiến: `25`.

**Thử lỗi compiler:** Thay `row` thành chuỗi: không thể XOR số với chuỗi.

## Liên hệ

- [[Knowledge/Rust/as|as]] giải thích phép đổi kiểu số; [[Knowledge/Rust/const|const]] liên quan seed cấu hình.
- Các vị trí dùng trong game được giải thích trong [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|bộ review theo task]].

## Tự kiểm tra

Tính tay biểu diễn nhị phân của 5 XOR 3.
