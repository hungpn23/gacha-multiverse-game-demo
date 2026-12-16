---
status: To Do
milestone: 6
phase: rewrite
---
# 41 - Chặn đường bằng cây và đá

## Mục đích

Khôi phục lối đi 11 cột và các ô bị cây đá chặn.

## Phạm vi

Đưa vào hai dải biên, cây đá trên cỏ và quy tắc chừa cột giữa. Giữ mật độ tăng theo độ khó và thứ tự RNG của bản cũ. World sở hữu dữ liệu ô chặn gắn với vòng đời hàng. Cú nhảy kiểm tra ô đích trước khi bắt đầu, và gỗ dùng cùng dữ liệu để chặn dịch ngang. Khi thêm lại các lượt RNG của cây đá, đối chiếu lại loại hàng sinh tiếp theo từ cùng seed.

## Kiểm tra trong game

Chạy `cargo run`. Thử nhảy vào cây, đá và vượt cột ±5, nhảy vào ô trống, đứng trên gỗ bị chặn ở biên. Chơi lại và so các ô bị chặn với bản cũ.

## Đối chiếu

[`legacy-src/scene/terrain.rs`](../../legacy-src/scene/terrain.rs), [`legacy-src/player.rs`](../../legacy-src/player.rs), [`legacy-src/scene/river.rs`](../../legacy-src/scene/river.rs).

## Thứ tự

Sau [[Board/35 - Gắn và gỡ RidingLog khi đứng trên gỗ|thẻ 35]], [[Board/40 - Sinh và dọn bản đồ theo seed|thẻ 40]].
