---
status: To Do
milestone: 7
phase: rewrite
---
# 43 - Tính và hiển thị điểm tiến xa

## Mục đích

Khôi phục điểm tiến xa và hiển thị đúng theo vòng đời lượt.

## Phạm vi

Điểm là hàng xa nhất đã đáp về phía −Z. HUD ở góc trên trái hiện trong `Playing`. Màn thua hiện Score của lượt vừa kết thúc, sau đó điểm trở về 0 khi chơi lại.

## Kiểm tra trong game

Chạy `cargo run`. Nhảy tới, nhảy ngang, đi lùi rồi quay lại hàng cũ. Điểm chỉ tăng khi đáp xuống một hàng xa hơn. Kiểm tra Score ở màn thua và HUD về 0 khi chơi lại.

## Đối chiếu

[`legacy-src/game/score.rs`](../../legacy-src/game/score.rs), [`legacy-src/game/screens.rs`](../../legacy-src/game/screens.rs).

## Thứ tự

Sau [[Board/26 - Cho Player nhảy trong map|thẻ 26]], [[Board/39 - Nối nút bắt đầu và chơi lại với GamePlugin|thẻ 39]], [[Board/40 - Sinh và dọn bản đồ theo seed|thẻ 40]].
