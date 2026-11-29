---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Duration

**Mức độ:** Chưa đánh giá.

`std::time::Duration` biểu diễn một khoảng thời gian không âm, như 5 giây hay 16 mili giây. Nó không phải thời điểm trên đồng hồ. Trong game, `time.delta()` trả khoảng thời gian của lượt cập nhật để đồng hồ sinh kẻ địch biết cần tiến thêm bao lâu.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Mỗi ví dụ là chương trình Rust độc lập: chép code vào `tmp/duration-example.rs`, rồi chạy `rustc --edition 2024 tmp/duration-example.rs -o tmp/duration-example && ./tmp/duration-example`. Các ví dụ chỉ mô phỏng thời gian, không cần Bevy hay cửa sổ game.

## Ví dụ 1 — Chu kỳ sinh kẻ địch

Mô phỏng khoảng chờ 5 giây. Kết quả dự kiến: `5 giây`.

```rust
use std::time::Duration;

fn main() {
    let spawn_interval = Duration::from_secs(5);
    println!("{} giây", spawn_interval.as_secs());
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** thay `5` bằng `"5"`; hàm cần số nguyên không âm, không phải chuỗi.

## Ví dụ 2 — Cộng hai lượt cập nhật

Giả lập 4 giây rồi thêm 1 giây; kết quả dự kiến `5 giây`.

```rust
use std::time::Duration;

fn main() {
    let first_update = Duration::from_secs(4);
    let second_update = Duration::from_secs(1);
    let total = first_update + second_update;
    println!("{} giây", total.as_secs());
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** đổi `second_update` thành số `1`; không thể cộng trực tiếp `Duration` với số nguyên.

## Ví dụ 3 — Một lượt ngắn hơn giây

Giả lập lượt cập nhật 500 mili giây. Kết quả dự kiến: `0.5 giây`.

```rust
use std::time::Duration;

fn main() {
    let frame_time = Duration::from_millis(500);
    println!("{} giây", frame_time.as_secs_f32());
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** thay `500` bằng `0.5`; `from_millis` cần số nguyên. `Duration::from_secs_f32(-1.0)` có thể biên dịch nhưng gây panic lúc chạy vì khoảng thời gian âm không hợp lệ.

## Liên quan

- [[Knowledge/Bevy/Time|Time]]: cung cấp khoảng thời gian giữa hai lượt cập nhật của game.
- [[Knowledge/Bevy/Timer|Timer]]: nhận một `Duration` khi cập nhật đồng hồ sinh kẻ địch.
- [[Knowledge/Game-Development/Frame|Frame]]: giải thích vì sao thời gian giữa các lượt có thể khác nhau.

## Tự kiểm tra

1. `Duration` mô tả khoảng thời gian hay thời điểm cụ thể?
2. 500 mili giây tương đương bao nhiêu giây?
3. Vì sao truyền số `5` trực tiếp vào hàm yêu cầu `Duration` gây lỗi kiểu?

Đã biên dịch và chạy ba ví dụ, kết quả đúng như dự kiến. Chưa thử các biến thể gây lỗi compiler hoặc panic.
