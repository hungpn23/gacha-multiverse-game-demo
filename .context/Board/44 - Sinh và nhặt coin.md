---
status: To Do
milestone: 7
phase: rewrite
---
# 44 - Sinh và nhặt coin

## Mục đích

Khôi phục vị trí coin, cách nhặt và HUD đếm coin của bản cũ.

## Phạm vi

Đặt coin cố định ở x = 0, z = −1 và rải coin ở ô cỏ hợp lệ bằng RNG riêng của hàng. Nhặt đúng ô đã đáp khi Player không còn nhảy, xóa coin và tăng số đếm một lần. HUD của coin ở góc trên phải, hiện trong `Playing`. Reset số đếm và sinh lại coin khi chơi lại.

## Kiểm tra trong game

Chạy `cargo run`. Nhặt coin đầu tiên và một coin sinh theo seed. Đối chiếu vị trí với bản cũ, thử quay lại ô đã nhặt, sau đó chơi lại và kiểm tra coin xuất hiện lại với bộ đếm 0.

## Đối chiếu

[`legacy-src/scene/coins.rs`](../../legacy-src/scene/coins.rs), [`legacy-src/scene/generation.rs`](../../legacy-src/scene/generation.rs).

## Thứ tự

Sau [[Board/40 - Sinh và dọn bản đồ theo seed|thẻ 40]], [[Board/41 - Chặn đường bằng cây và đá|thẻ 41]].
