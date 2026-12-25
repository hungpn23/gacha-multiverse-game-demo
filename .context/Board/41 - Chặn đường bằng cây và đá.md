---
status: In Progress
milestone: 6
phase: rewrite
---
# 41 - Chặn đường bằng cây và đá

## Mục đích

Khôi phục lối đi 11 cột và các ô bị cây đá chặn.

## Phạm vi

- Trên map thử, đặt đá ở cột `X = -6` và `X = 6`, một cây và một đá trên cỏ, chừa cột giữa. Cú nhảy kiểm tra ô đích trước khi bắt đầu. Khi gỗ chở Player tới biên, cùng quy tắc ô chặn giữ Player tại chỗ trong lúc gỗ vẫn trôi. Player rơi xuống nước khi dưới chân hết gỗ.
- Sau thẻ 40, gắn dữ liệu ô chặn với vòng đời hàng, giữ mật độ cây đá tăng theo độ khó và thứ tự RNG của bản cũ. Đối chiếu lại loại hàng sinh tiếp theo từ cùng seed.

## Kiểm tra trong game

Chạy `cargo run`. Thử nhảy vào cây, đá và vượt cột ±5, rồi thử nhảy vào ô trống. Đứng trên gỗ cho tới khi bị đá giữ lại và kiểm tra Player chỉ thua sau khi gỗ trôi khỏi chân. Sau thẻ 40, chơi lại và so các ô bị chặn với bản cũ từ cùng seed.

## Đối chiếu

[`legacy-src/scene/terrain.rs`](../../legacy-src/scene/terrain.rs), [`legacy-src/player.rs`](../../legacy-src/player.rs), [`legacy-src/scene/river.rs`](../../legacy-src/scene/river.rs).

## Thứ tự

Sau [[Board/35 - Gắn và gỡ RidingLog khi đứng trên gỗ|thẻ 35]], [[Board/40 - Sinh và dọn bản đồ theo seed|thẻ 40]].
