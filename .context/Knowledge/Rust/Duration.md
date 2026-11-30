---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Duration

**Mức độ:** Chưa đánh giá.

`std::time::Duration` biểu diễn một khoảng thời gian không âm, như 5 giây hay 16 mili giây. Nó không phải thời điểm trên đồng hồ. `as_secs()` lấy phần giây nguyên, còn `as_secs_f32()` biểu diễn số giây bằng số thực, gồm cả phần lẻ. Ví dụ, `time.delta()` trả khoảng thời gian của lượt cập nhật để đồng hồ sinh kẻ địch biết cần tiến thêm bao lâu.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Ví dụ là chương trình Rust độc lập: chép code vào `tmp/duration-example.rs`, rồi chạy `rustc --edition 2024 tmp/duration-example.rs -o tmp/duration-example && ./tmp/duration-example`. Ví dụ chỉ mô phỏng thời gian, không cần Bevy hay cửa sổ game.

## Ví dụ — Chu kỳ sinh kẻ địch

Mô phỏng khoảng chờ 5 giây. Kết quả dự kiến: `5 giây`.

```rust
use std::time::Duration;

fn main() {
    let spawn_interval = Duration::from_secs(5);
    println!("{} giây", spawn_interval.as_secs());
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** thay `5` bằng `"5"`; hàm cần số nguyên không âm, không phải chuỗi.

## Liên quan

- [[Knowledge/Bevy/Time|Time]]: cung cấp khoảng thời gian giữa hai lượt cập nhật của game.
- [[Knowledge/Bevy/Timer|Timer]]: nhận một `Duration` khi cập nhật đồng hồ sinh kẻ địch.
- [[Knowledge/Game-Development/Frame|Frame]]: giải thích vì sao thời gian giữa các lượt có thể khác nhau.
