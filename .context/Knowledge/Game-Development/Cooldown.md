---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/game-development
---
# Khoảng nghỉ giữa các đòn

**Mức độ:** Chưa đánh giá.

Khoảng nghỉ (*cooldown*) là thời gian phải đợi trước khi một hành động có thể xảy ra tiếp. Ví dụ, sau khi nhân vật nhận một đòn, phải chờ 1 giây thời gian game trước khi có thể nhận đòn khác. Khoảng nghỉ được dùng chung cho mọi kẻ địch chạm nhân vật, nên nhiều con chạm cùng lượt không gây nhiều đòn ngay lập tức.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với ví dụ độc lập, chép code vào `tmp/cooldown-example.rs` rồi chạy `rustc --edition 2024 tmp/cooldown-example.rs -o tmp/cooldown-example && ./tmp/cooldown-example`. Ví dụ giản lược logic game, không mở cửa sổ.

## Ví dụ — Bắt đầu khoảng nghỉ sau đòn

Nhân vật nhận một đòn rồi đặt thời gian chờ 1 giây. Kết quả dự kiến: `Máu: 4, chờ: 1`.

```rust
fn main() {
    let mut health = 5;
    let mut seconds_until_next_hit = 0.0;
    if seconds_until_next_hit <= 0.0 {
        health -= 1;
        seconds_until_next_hit = 1.0;
    }
    println!("Máu: {health}, chờ: {seconds_until_next_hit}");
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** bỏ `mut` khỏi `seconds_until_next_hit`; không thể gán lại biến bất biến.

## Liên quan

- [[Knowledge/Game-Development/Health|Máu nhân vật]]: dữ liệu được giảm khi đòn hợp lệ.
- [[Knowledge/Bevy/Time|Time]]: cung cấp thời gian của lượt cập nhật để giảm khoảng nghỉ trong game.
- [[Knowledge/Rust/break|break]]: kết thúc vòng kiểm tra sau khi đã nhận một đòn.
