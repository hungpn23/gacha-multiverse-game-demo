---
status: To Do
milestone: 4
phase: rewrite
---
# 32 - Cho một xe chạy vòng trên hàng đường

## Mục đích

Đưa xe con, xe tải và chuyển động trên làn đường từ bản cũ vào `WorldPlugin`.

## Phạm vi

Dùng một làn thử để đưa vào hình xe, vạch đường, seed riêng của làn, hai hướng chạy, khoảng cách, số xe và tốc độ theo độ khó. Giữ quay vòng ở X = ±24 m và nhịp chuyển động cùng làn. Thẻ 40 gắn phần này vào hệ thống sinh hàng.

## Kiểm tra trong game

Chạy `cargo run`. Quan sát xe con và xe tải chạy cùng hướng trên một làn, giữ khoảng cách khi qua mép. Đối chiếu hai hàng thử có seed khác nhau và cấu hình độ khó với bản cũ.

## Đối chiếu

[`legacy-src/scene/traffic.rs`](../../legacy-src/scene/traffic.rs), [`legacy-src/scene/generation.rs`](../../legacy-src/scene/generation.rs).

## Thứ tự

Sau [[Board/31 - Reset nhân vật và camera khi chơi lại|thẻ 31]].
