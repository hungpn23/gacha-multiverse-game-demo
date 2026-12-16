---
status: To Do
milestone: 5
phase: rewrite
---
# 37 - Cho tàu chạy theo chu kỳ cảnh báo

## Mục đích

Đưa ray, đèn cảnh báo và tàu theo đúng chu kỳ của bản cũ.

## Phạm vi

Giữ hình ray, vị trí và nhịp đèn, seed của làn, pha chờ ban đầu, hướng và tốc độ `40..<44 m/s`. Sau mỗi chuyến có 3 giây chờ, 1 giây cảnh báo rồi tàu đi qua. Dùng cùng kiểm tra va chạm với xe khi tàu hiện. Thẻ 40 gắn vào quá trình sinh hàng.

## Kiểm tra trong game

Chạy `cargo run`. Quan sát ít nhất hai chu kỳ. Đèn chỉ nháy ở pha cảnh báo. Tàu chỉ hiện và có thể cán Player trong pha chạy.

## Đối chiếu

[`legacy-src/scene/traffic.rs`](../../legacy-src/scene/traffic.rs), [`legacy-src/config.rs`](../../legacy-src/config.rs).

## Thứ tự

Sau [[Board/33 - Báo kết thúc lượt khi đụng xe|thẻ 33]].
