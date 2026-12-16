---
status: To Do
milestone: 4
phase: rewrite
---
# 33 - Báo kết thúc lượt khi đụng xe

## Mục đích

Giữ điều kiện xe cán và hiệu ứng thua của bản cũ.

## Phạm vi

Sau khi cập nhật vị trí, so hàng từ Z hiển thị đã làm tròn và khoảng ngang giữa Player với xe đang hiện. Giữ bán kính va chạm ngang của Player `0.35 m`. Khi chạm, làm dẹt Player và gửi `RunRequest::End`. Tàu dùng chung bước kiểm tra ở thẻ 37.

## Kiểm tra trong game

Chạy `cargo run`. Thử đứng cùng hàng, khác hàng, vừa chạm biên va chạm và ở ngoài tầm. Chỉ va chạm hợp lệ làm dẹt Player và kết thúc lượt.

## Đối chiếu

[`legacy-src/scene/traffic.rs`](../../legacy-src/scene/traffic.rs), [`legacy-src/config.rs`](../../legacy-src/config.rs).

## Thứ tự

Sau [[Board/32 - Cho một xe chạy vòng trên hàng đường|thẻ 32]].
