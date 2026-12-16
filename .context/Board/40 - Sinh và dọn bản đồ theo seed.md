---
status: To Do
milestone: 6
phase: rewrite
---
# 40 - Sinh và dọn bản đồ theo seed

## Mục đích

Thay map cố định bằng bản đồ sinh liên tục của bản cũ.

## Phạm vi

Dùng cùng seed và thứ tự lấy số ngẫu nhiên để sinh hàng cỏ, đường, ray và sông. Giữ vùng đầu an toàn, tỉ lệ loại hàng, giới hạn chuỗi nguy hiểm và đường cong độ khó theo quãng đường. Gắn xe, tàu, gỗ và hình nền vào entity hàng. Sinh tới 20 hàng phía trước Player, dọn quá 10 hàng phía sau mốc camera và dọn dữ liệu thuộc hàng. Khi chơi lại, khôi phục bộ sinh và tạo lại cùng map. Cây đá và coin được nối ở thẻ 41 và 44, đối chiếu lại seed sau khi cả hai đã vào.

## Kiểm tra trong game

Chạy `cargo run`. Đối chiếu chuỗi hàng, xe, tàu và gỗ với bản cũ từ cùng seed. Tiến đủ xa để thấy hàng cũ được dọn và độ khó đổi theo quãng đường. Chơi lại và kiểm tra map trở về mốc đầu.

## Đối chiếu

[`legacy-src/scene/generation.rs`](../../legacy-src/scene/generation.rs), [`legacy-src/config.rs`](../../legacy-src/config.rs).

## Thứ tự

Sau [[Board/32 - Cho một xe chạy vòng trên hàng đường|thẻ 32]], [[Board/34 - Dùng chung chuyển động quay vòng cho xe và gỗ|thẻ 34]], [[Board/37 - Cho tàu chạy theo chu kỳ cảnh báo|thẻ 37]], [[Board/39 - Nối nút bắt đầu và chơi lại với GamePlugin|thẻ 39]].
