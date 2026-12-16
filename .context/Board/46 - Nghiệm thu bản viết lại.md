---
status: To Do
milestone: 7
phase: rewrite
---
# 46 - Nghiệm thu bản viết lại

## Mục đích

Xác nhận `src` thay được toàn bộ game ở `legacy-src`.

## Phạm vi

Chạy hai bản với cùng cấu hình trong thư mục kiểm tra riêng. Đối chiếu vòng chơi, nhảy và phím chờ, đồ họa, camera, map cùng seed, các điều kiện thua, độ khó, điểm, coin, kỷ lục và reset. Kiểm tra bản mới chạy độc lập bằng `cargo run` từ root và review tên, trách nhiệm module, quyền truy cập và lịch system.

## Kiểm tra trong game

Bắt đầu, đi qua từng loại địa hình, chủ động thua theo từng điều kiện, xem điểm và kỷ lục, rồi chơi lại nhiều lượt. Ghi các sai lệch có thể quan sát và giải quyết trước khi đánh dấu hoàn tất.

## Đối chiếu

[`legacy-src/main.rs`](../../legacy-src/main.rs).

## Thứ tự

Sau [[Board/39 - Nối nút bắt đầu và chơi lại với GamePlugin|thẻ 39]], [[Board/41 - Chặn đường bằng cây và đá|thẻ 41]], [[Board/42 - Kết thúc lượt khi tụt khỏi camera|thẻ 42]], [[Board/43 - Tính và hiển thị điểm tiến xa|thẻ 43]], [[Board/44 - Sinh và nhặt coin|thẻ 44]], [[Board/45 - Lưu và hiển thị kỷ lục|thẻ 45]].
