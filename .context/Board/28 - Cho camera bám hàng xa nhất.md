---
status: To Do
milestone: 2
phase: rewrite
---
# 28 - Cho camera bám hàng xa nhất

## Mục đích

Khôi phục camera trực giao bám tiến độ và dịch ngang như bản cũ.

## Phạm vi

Tách dữ liệu bám vào `CameraRig`. Camera dùng hàng đã đáp xa nhất cho Z, dùng X hiển thị cho bám ngang và giới hạn ngang theo phạm vi world. Giữ đích bám trước 3.5 ô và tốc độ nội suy 5/s, giới hạn trọng số tối đa một. Đọc sau cập nhật Player và dùng cùng cách dựng transform cho khởi tạo, bám và reset. Bám sau khi gỗ chở thuộc thẻ 36. Tự cuộn và điều kiện thua thuộc thẻ 42.

## Kiểm tra trong game

Chạy `cargo run`. Nhảy tiến, lùi, ngang rồi liên tục hai ô. Camera ghi nhận từng ô đã đáp, không lùi mốc Z khi Player đi lùi, và dịch ngang theo Player. Đổi kích thước cửa sổ và kiểm tra chiều rộng của vùng nhìn.

## Đối chiếu

[`legacy-src/camera.rs`](../../legacy-src/camera.rs), [`legacy-src/config.rs`](../../legacy-src/config.rs).

## Thứ tự

Sau [[Board/26 - Cho Player nhảy trong map|thẻ 26]].
