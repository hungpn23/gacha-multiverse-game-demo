---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/game-development
---
# Máu nhân vật

**Mức độ:** Chưa đánh giá.

Máu là một con số biểu thị lượng sát thương nhân vật còn có thể chịu. Ví dụ, nhân vật bắt đầu với 5 máu, mỗi lần kẻ địch áp sát hợp lệ giảm 1; khi về 0, giao diện thông báo hết máu và không giảm tiếp.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với ví dụ độc lập, chép code vào `tmp/health-example.rs` rồi chạy `rustc --edition 2024 tmp/health-example.rs -o tmp/health-example && ./tmp/health-example`. Ví dụ là Rust thuần, mô phỏng dữ liệu và không mở game.

## Ví dụ — Nhân vật bị chạm

Bắt đầu 5 máu, nhận một đòn thì còn 4. Kết quả dự kiến: `Máu: 4`.

```rust
fn main() {
    let mut health: u32 = 5;
    health -= 1;
    println!("Máu: {health}");
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** bỏ `mut` khỏi `health`; không thể thay đổi biến bất biến.

## Liên quan

- [[Knowledge/Game-Development/Cooldown|Khoảng nghỉ giữa các đòn]]: kiểm soát khi nào được trừ máu tiếp.
- [[Knowledge/Game-Development/Collision|Va chạm với vật cản]]: cùng dùng vị trí trong cảnh, nhưng sát thương có thể được xác định riêng bằng khoảng cách tới kẻ địch.
- [[Knowledge/Bevy/Text|Text]]: hiển thị lượng máu trên màn hình.
