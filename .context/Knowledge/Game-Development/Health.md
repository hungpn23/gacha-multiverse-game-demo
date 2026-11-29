---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/game-development
---
# Máu nhân vật

**Mức độ:** Chưa đánh giá.

Máu là một con số biểu thị lượng sát thương nhân vật còn có thể chịu. Trong game hiện tại, nhân vật bắt đầu với 5 máu, mỗi lần kẻ địch áp sát hợp lệ giảm 1; khi về 0, giao diện thông báo hết máu và không giảm tiếp. Màn hình kết thúc trận đầy đủ thuộc task khác.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Với mỗi ví dụ độc lập, chép code vào `tmp/health-example.rs` rồi chạy `rustc --edition 2024 tmp/health-example.rs -o tmp/health-example && ./tmp/health-example`. Ví dụ là Rust thuần, mô phỏng dữ liệu và không mở game.

## Ví dụ 1 — Nhân vật bị chạm

Bắt đầu 5 máu, nhận một đòn thì còn 4. Kết quả dự kiến: `Máu: 4`.

```rust
fn main() {
    let mut health: u32 = 5;
    health -= 1;
    println!("Máu: {health}");
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** bỏ `mut` khỏi `health`; không thể thay đổi biến bất biến.

## Ví dụ 2 — Dừng ở 0

Khi máu đã bằng 0, không trừ tiếp. Kết quả dự kiến: `Máu: 0`.

```rust
fn main() {
    let mut health: u32 = 0;
    if health > 0 { health -= 1; }
    println!("Máu: {health}");
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** đổi điều kiện thành `if health`; Rust cần điều kiện boolean. Nếu bỏ điều kiện rồi trừ từ 0, hành vi tràn phụ thuộc cấu hình kiểm tra overflow; không nên dựa vào kết quả đó.

## Ví dụ 3 — Nhận biết hết máu

Sau một đòn cuối, game có thể kiểm tra máu để hiển thị thông báo. Kết quả dự kiến: `Hết máu`.

```rust
fn main() {
    let mut health: u32 = 1;
    health -= 1;
    if health == 0 {
        println!("Hết máu");
    }
}
```

Chạy lệnh ở phần chuẩn bị. **Thử lỗi compiler:** thay `health == 0` bằng `health == "0"`; không thể so sánh số nguyên với chuỗi. Thay điều kiện thành `health == 1` vẫn biên dịch nhưng báo sai thời điểm hết máu.

## Liên quan

- [[Knowledge/Game-Development/Cooldown|Khoảng nghỉ giữa các đòn]]: kiểm soát khi nào được trừ máu tiếp.
- [[Knowledge/Game-Development/Collision|Va chạm với vật cản]]: cùng dùng vị trí trong cảnh, nhưng sát thương hiện được xác định riêng bằng khoảng cách tới kẻ địch.
- [[Knowledge/Bevy/Text|Text]]: hiển thị lượng máu trên màn hình.

## Tự kiểm tra

1. Nhân vật có 5 máu, nhận 3 đòn hợp lệ thì còn bao nhiêu?
2. Tại sao code cần tránh trừ tiếp khi máu đã bằng 0?
3. Hiển thị hết máu có đồng nghĩa game đã có đầy đủ màn hình kết thúc trận không?

Đã biên dịch và chạy ba ví dụ, kết quả đúng như dự kiến. Chưa thử các biến thể gây lỗi compiler hoặc overflow.
