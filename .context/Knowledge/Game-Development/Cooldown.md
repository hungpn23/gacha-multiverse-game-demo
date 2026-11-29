---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/game-development
---
# Khoảng nghỉ giữa các đòn

**Mức độ:** Chưa đánh giá.

Khoảng nghỉ (*cooldown*) là thời gian phải đợi trước khi một hành động có thể xảy ra tiếp. Trong game, sau khi nhân vật nhận một đòn, phải chờ 1 giây thời gian game trước khi có thể nhận đòn khác. Khoảng nghỉ được dùng chung cho mọi kẻ địch chạm nhân vật, nên nhiều con chạm cùng lượt không gây nhiều đòn ngay lập tức.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với mỗi ví dụ độc lập, chép code vào `tmp/cooldown-example.rs` rồi chạy `rustc --edition 2024 tmp/cooldown-example.rs -o tmp/cooldown-example && ./tmp/cooldown-example`. Ví dụ giản lược logic game, không mở cửa sổ.

## Ví dụ 1 — Bắt đầu khoảng nghỉ sau đòn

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

## Ví dụ 2 — Giảm thời gian chờ

Sau lượt cập nhật kéo dài 0.25 giây, khoảng nghỉ giảm từ 1 xuống 0.75 giây. Kết quả dự kiến: `Còn chờ: 0.75`.

```rust
fn main() {
    let mut seconds_until_next_hit = 1.0;
    let delta_seconds = 0.25;
    if seconds_until_next_hit > 0.0 {
        seconds_until_next_hit -= delta_seconds;
        if seconds_until_next_hit < 0.0 { seconds_until_next_hit = 0.0; }
    }
    println!("Còn chờ: {seconds_until_next_hit}");
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** thay `delta_seconds = 0.25` bằng chuỗi `"0.25"`; không thể trừ chuỗi khỏi số. Nếu trừ sai khoảng thời gian nhưng vẫn đúng kiểu, compiler không phát hiện nhịp sát thương sai.

## Ví dụ 3 — Nhiều kẻ địch cùng chạm

Hai kẻ địch cùng chạm trong một lượt; vòng lặp chỉ trừ máu một lần rồi dừng. Kết quả dự kiến: `Máu: 4`.

```rust
fn main() {
    let mut health = 5;
    let touching_enemies = [true, true];
    for touching in touching_enemies {
        if !touching { continue; }
        health -= 1;
        break;
    }
    println!("Máu: {health}");
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** thay một `true` trong mảng bằng `1`; các phần tử phải cùng kiểu. Bỏ `break` vẫn biên dịch nhưng trừ hai máu trong cùng lượt.

## Liên quan

- [[Knowledge/Game-Development/Health|Máu nhân vật]]: dữ liệu được giảm khi đòn hợp lệ.
- [[Knowledge/Bevy/Time|Time]]: cung cấp thời gian của lượt cập nhật để giảm khoảng nghỉ trong game.
- [[Knowledge/Rust/break|break]]: kết thúc vòng kiểm tra sau khi đã nhận một đòn.

## Tự kiểm tra

1. Vì sao cần trừ thời gian đã trôi qua khỏi khoảng nghỉ ở mỗi lượt cập nhật?
2. Nếu hai kẻ địch cùng chạm khi khoảng nghỉ đã hết, nhân vật mất mấy máu?
3. Khoảng nghỉ có tiếp tục giảm khi nhân vật tạm thời không chạm kẻ địch không?

Đã biên dịch và chạy ba ví dụ, kết quả đúng như dự kiến. Chưa thử các biến thể gây lỗi compiler hoặc overflow.
