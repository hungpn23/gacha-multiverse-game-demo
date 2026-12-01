---
type: map
tags:
  - domain/project
---
# Overview

## Mục tiêu

Xây dựng game kiểu Crossy Road: người chơi nhảy qua các hàng đường, đường ray và sông để tiến xa nhất có thể, tránh chướng ngại và thu thập coin. Hình ảnh dự kiến dùng các khối 3D đơn giản, góc nhìn từ trên chếch xuống và màu sắc theo ảnh tham khảo.

## Phạm vi dự kiến

Game có thế giới sinh liên tục, camera di chuyển theo tiến độ, điểm số, màn hình kết thúc và chơi lại. Công việc được chia thành các mốc từ dựng cảnh ban đầu đến bổ sung chướng ngại và hoàn thiện giao diện.

[[Requirements|Yêu cầu chi tiết]] mô tả cách chơi, hình ảnh, kỹ thuật và các mốc thực hiện. Kiến thức đã học được giữ trong [[Maps/Project map|bản đồ kiến thức]].

## Trạng thái hiện tại

Game có menu bắt đầu và màn kết thúc hiển thị điểm, kỷ lục được lưu cục bộ, cho phép chơi lại. Thế giới sinh liên tục các hàng cỏ có cây, đá và coin xen kẽ đường có xe, đường ray có tàu và sông có gỗ trôi. Càng đi xa, xe nhanh và đông hơn, cây đá trong khu chơi dày hơn đến mức trần.

Mỗi hàng có nền chính từ X = -12 đến 12. Khu vực chơi nằm từ X = -5 đến 5: cột giữa và 5 ô mỗi bên. Các ô từ -14 đến -6 và từ 6 đến 14 được phủ kín cây hoặc đá, kể cả ở hai dải cỏ ngoài nền chính, để chặn nhân vật một cách tự nhiên. Khi đang trôi trên gỗ, nhân vật cũng dừng trước ô bị chặn; nếu gỗ trôi khỏi vị trí có thể đỡ nhân vật thì nhân vật rơi xuống nước. Cách sinh và kiểm tra biên nằm trong [[Codebase/Review theo task/09 - Sinh các hàng cỏ liên tục|hướng dẫn task 09]] và [[Codebase/Review theo task/16 - Đứng trên gỗ và rơi xuống nước|task 16]].

Tàu chạy với tốc độ từ 40 đến dưới 44 đơn vị/giây; sau mỗi lượt tàu qua, chu kỳ bắt đầu ngay 3 giây chờ rồi đèn nhấp nháy 1 giây trước lượt tiếp theo. Chi tiết cách tính và mã nguồn nằm trong [[Codebase/Review theo task/14 - Thêm đường ray và tàu|hướng dẫn task 14]]. Nhân vật có thể nhặt coin, trôi cùng gỗ và thua khi rơi nước, bị cuốn khỏi màn hình, bị xe hoặc tàu cán, hoặc bị camera bỏ lại. Điểm thể hiện hàng xa nhất đã đạt tới.
