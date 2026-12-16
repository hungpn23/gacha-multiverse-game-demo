---
status: To Do
milestone: 2
phase: rewrite
---
# 25 - In vị trí nhân vật bằng DebugPlugin

## Mục đích

Có phép đo nhanh để so tọa độ thực khi chuyển các phần di chuyển, reset và camera.

## Phạm vi

Giữ phím P in `Transform.translation` qua `DebugPlugin`. Đây là công cụ kiểm tra của bản viết lại. Game vẫn dùng được mọi điều khiển từ bản cũ khi tắt plugin debug.

## Kiểm tra trong game

Chạy `cargo run`, bấm P một lần và kiểm tra có một dòng tọa độ. Tọa độ khớp điểm gốc đối với hình Player đang sử dụng.

## Đối chiếu

[[Requirements#6. Trạng thái game và UI|Công cụ kiểm tra trong Requirements]].

## Thứ tự

Sau [[Board/23 - Dựng bản đồ lưới ô vuông|thẻ 23]].
