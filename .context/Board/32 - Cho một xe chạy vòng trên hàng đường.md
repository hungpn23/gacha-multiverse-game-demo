---
status: To Do
milestone: 4
phase: rewrite
---
# 32 - Cho một xe chạy vòng trên hàng đường

## Mục đích

Đưa xe con, xe tải và chuyển động trên làn đường từ bản cũ vào `WorldPlugin`.

## Phạm vi

Dùng một làn thử để đưa vào hình xe, vạch đường, seed riêng của làn và hai hướng chạy. Số xe và tốc độ vẫn theo độ khó của bản cũ. Xe cùng làn chạy cùng hướng, cùng tốc độ và cách đều trên vòng dài 36 m. Tâm xe quay vòng ở X = ±18 m và giữ phần quãng đường đã vượt mép. Xe con và xe tải di chuyển trong cả `Menu`, `Playing` và `GameOver`.

Player chỉ được nhảy trong 11 cột từ X = −5 đến X = 5, tính cả hai đầu. Luật chặn ô đích thuộc [[Board/41 - Chặn đường bằng cây và đá|thẻ 41]]. Thẻ 40 gắn làn đường và xe vào hệ thống sinh hàng.

## Kiểm tra trong game

Chạy `cargo run`. Quan sát xe vẫn chạy trước khi nhấn Enter, trong lúc chơi và sau khi kết thúc lượt. Kiểm tra xe con và xe tải giữ khoảng cách khi quay vòng qua cả hai mép. Đứng ở X = −5 và X = 5 để kiểm tra xe đã khuất khỏi khung hình khi quay vòng. Đối chiếu hướng, số xe và tốc độ của hai hàng thử theo seed và độ khó với bản cũ, dùng vòng 36 m để kiểm tra khoảng cách.

## Đối chiếu

[`legacy-src/scene/traffic.rs`](../../legacy-src/scene/traffic.rs), [`legacy-src/scene/generation.rs`](../../legacy-src/scene/generation.rs).

## Thứ tự

Sau [[Board/31 - Reset nhân vật và camera khi chơi lại|thẻ 31]].
