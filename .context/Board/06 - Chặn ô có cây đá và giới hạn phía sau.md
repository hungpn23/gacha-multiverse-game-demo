---
status: Done
milestone: 2
---
# 06 - Chặn ô có cây đá và giới hạn phía sau

## Mục đích

Làm cho lưới có vật cản và không cho nhân vật đi ra ngoài giới hạn phía sau camera.

## Phạm vi

Đánh dấu các ô bị cây hoặc đá chiếm trong cảnh tĩnh; từ chối bước nhảy vào ô bị chặn và bước lùi vượt giới hạn phía sau.

## Kết quả cần thấy

Chạy `cargo run` từ thư mục gốc. Nhảy thử vào cây, đá và mép sau: nhân vật ở nguyên vị trí; các ô trống vẫn đi được.

## Thứ tự và yêu cầu liên quan

Hoàn thành [[Board/05 - Nhảy theo ô và nhận lệnh liên tiếp|thẻ 05]] trước. Xem [[Requirements#4. Người chơi|yêu cầu liên quan]] và [[Requirements#8. Cách làm việc|các mốc thực hiện]].
