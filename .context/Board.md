---
folia-board: true
card-folder: Board Cards
folia-view: board
columns:
  - id: open
    title: Open
  - id: in-progress
    title: In Progress
  - id: testing
    title: Testing
  - id: done
    title: Done
---

# Board

Board theo dõi công việc theo mục tiêu; thông tin dự án và nhật ký ở [[Overview]].

- **Open:** Việc đã ghi nhận và chưa bắt đầu. Task mới phát sinh có thể được tạo tại đây.
- **In Progress:** Đang thực hiện hoặc sửa lỗi.
- **Testing:** Đã hoàn tất phần thực hiện và đang chờ hoặc đang được kiểm tra theo điều kiện hoàn thành.
- **Done:** Đã kiểm tra và đạt điều kiện hoàn thành. Nếu chưa đạt khi Testing, chuyển lại In Progress.
- Gắn tag `bug` cho lỗi. `re-open` chỉ dành cho thẻ chuyển từ Done về Open; ghi lý do và gắn tag thủ công.
- Checklist phù hợp với bước nhỏ; tạo thẻ con khi việc cần trạng thái riêng. Thẻ con cũng có thể có checklist và thẻ con khác. Ghi rõ việc bị chặn nếu có; không tự cho rằng plugin ngăn hoàn thành thẻ bị chặn.
- Mục tùy chọn dùng tag `optional`; bỏ qua là một quyết định cần ghi rõ, không tự coi là đã triển khai.
