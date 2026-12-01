---
status: Done
milestone: 3
---
# 09 - Sinh các hàng cỏ liên tục

## Mục đích

Cho thế giới tiếp tục mở rộng khi nhân vật tiến lên, đồng thời loại bỏ phần đã đi qua.

## Phạm vi

Sinh hàng cỏ từ seed, giữ các hàng đầu an toàn, rải cây đá và bảo đảm có lối đi. Sinh thêm khi còn dưới 20 hàng phía trước, dọn hàng quá 10 hàng phía sau camera; tổ chức vật thể theo từng hàng. Xác định giới hạn trái/phải cố định của bản đồ và không cho nhân vật nhảy ra ngoài hai giới hạn đó; giới hạn bản đồ độc lập với mép màn hình.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Đi tiếp thấy hàng cỏ mới cùng cây đá xuất hiện, không hết đường; dùng cùng seed thấy bố cục được tái hiện, các hàng cũ được dọn phía sau. Đi đến từng mép trái/phải rồi tiếp tục nhảy ra ngoài: nhân vật không vượt qua được; vẫn đi được trong phạm vi bản đồ.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/08 - Camera tự tiến và thua khi bị bỏ lại|thẻ 08]] trước. Xem [[Requirements#3. Thế giới dạng lưới và sinh hàng (strip) ngẫu nhiên|yêu cầu liên quan]] và [[Requirements#8. Cách làm việc|các mốc thực hiện]].
