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

Trước khi bắt đầu task, làm theo mục **Cách làm việc** trong `AGENTS.md` ở thư mục gốc của repo.

Mỗi thẻ có thuộc tính `task_id` dạng `move_004`, gồm tên ngắn gợi nhớ nội dung và số duy nhất trên board. Mỗi subtask có ID dạng `move_004_02`, gồm ID thẻ và số riêng trong thẻ, hiển thị cùng nội dung. ID viết thường, dùng dấu gạch dưới để phân cách. Với subtask là liên kết tới thẻ khác, ID nằm trong nhãn liên kết để vẫn giữ liên kết tới thẻ con. ID không thay đổi khi di chuyển, sắp xếp hoặc đổi tên; không tái sử dụng ID đã cấp. Khi được yêu cầu tạo thẻ hoặc subtask mới, chọn số chưa được dùng trong toàn bộ board cho thẻ và trong phạm vi thẻ cho subtask.

- **Open:** Việc đã ghi nhận và chưa bắt đầu. Task mới phát sinh có thể được tạo tại đây.
- **In Progress:** Đang thực hiện hoặc sửa lỗi.
- **Testing:** Đã hoàn tất phần thực hiện và đang chờ hoặc đang được kiểm tra theo điều kiện hoàn thành.
- **Done:** Đã kiểm tra và đạt điều kiện hoàn thành. Nếu chưa đạt khi Testing, chuyển lại In Progress.
- Gắn tag `bug` cho lỗi. `re-open` chỉ dành cho thẻ chuyển từ Done về Open; ghi lý do và gắn tag thủ công.
- Checklist phù hợp với bước nhỏ; tạo thẻ con khi việc cần trạng thái riêng. Thẻ con cũng có thể có checklist và thẻ con khác. Ghi rõ việc bị chặn nếu có; không tự cho rằng plugin ngăn hoàn thành thẻ bị chặn.
- Mục tùy chọn dùng tag `optional`; bỏ qua là một quyết định cần ghi rõ, không tự coi là đã triển khai.
