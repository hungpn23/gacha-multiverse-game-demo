# Viết lại demo-game

- Chuyển toàn bộ hành vi ở `legacy-src/` sang `src/`. Giữ lối chơi, điều khiển, hiển thị và dữ liệu lưu tương thích. Đọc `.context/Requirements.md` và thẻ đang làm để biết mục tiêu và phép kiểm tra.
- Agent viết code và chia mỗi lượt thành một scope nhỏ, nhất quán. Trước khi sửa, báo file dự kiến và kết quả cần thấy. Giữ thay đổi có sẵn trong working tree.
- Dùng tên diễn đạt vai trò và đơn vị, áp dụng quy tắc cách dòng trong AGENTS.md chung, rồi đọc lại diff trong ngữ cảnh. Tách hàm hoặc module khi ranh giới trách nhiệm giúp code dễ theo dõi và dễ sửa.
- Đối chiếu với `legacy-src/`, chạy check từ root và báo cách kiểm tra trong game. Sau mỗi scope, bàn giao để người dùng review trước bước tiếp theo.
- Khi được giao review, đối chiếu yêu cầu, hành vi liên quan và quy ước trong cả hai AGENTS.md. Mỗi phát hiện ghi file, dòng, tác động và quy ước bị vi phạm nếu có. Báo rõ bằng chứng và phần chưa xác minh.

# Quy ước code Bevy

- Định nghĩa các `const` của mỗi tính năng trong `config.rs` cùng cấp với `systems.rs` và `components.rs` của tính năng đó.
- Xếp tham số trong chữ ký system theo nhóm `Commands` → `Res`/`ResMut` → `Query`/`Single`. Đặt đầu vào có vị trí do Bevy quy định, chẳng hạn `In<T>` hoặc `On<E>`, ở đầu chữ ký.
