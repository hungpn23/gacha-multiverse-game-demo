---
status: To Do
milestone: 7
phase: rewrite
---
# 45 - Lưu và hiển thị kỷ lục

## Mục đích

Khôi phục kỷ lục trên màn thua và đọc được dữ liệu đã lưu của bản cũ.

## Phạm vi

Đọc cùng `highscore.txt` và giữ định dạng số nguyên. Cập nhật khi vượt kỷ lục, thay file qua `highscore.tmp`, giữ cách báo khi thiếu dữ liệu hợp lệ hoặc ghi thất bại. Màn GAME OVER hiển thị Best như `legacy-src/game/screens.rs` hiện tại. Menu của snapshot này chỉ có nút bắt đầu và gợi ý bàn phím.

## Kiểm tra trong game

Chạy từ một thư mục kiểm tra có file kỷ lục riêng. Thử lượt thấp hơn và cao hơn kỷ lục, đóng rồi mở game để xác nhận lưu bền. Kiểm tra các trường hợp file thiếu, file sai định dạng và vị trí ghi không khả dụng.

## Đối chiếu

[`legacy-src/game/high_score.rs`](../../legacy-src/game/high_score.rs), [`legacy-src/game/screens.rs`](../../legacy-src/game/screens.rs).

## Thứ tự

Sau [[Board/43 - Tính và hiển thị điểm tiến xa|thẻ 43]].
