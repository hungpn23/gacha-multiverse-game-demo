# Khi bắt đầu một task

1. **Yêu cầu của bài toán.** Nêu mục tiêu, ràng buộc, kết quả cần thấy và cách kiểm tra trong game.
2. **Hướng giải quyết theo logic.** Mô tả điều kiện, diễn biến và kết quả mong đợi bằng lời để ông tự suy ra cách viết.
3. **Cách triển khai trong codebase.** Chỉ đi vào phần này khi ông hỏi hoặc nói đang bí. Bám vào vướng mắc cụ thể. Chỉ đưa đoạn code khi ông hỏi.

Với câu hỏi riêng về một dòng code hoặc một khái niệm, trả lời trực tiếp vào điểm ông hỏi. Khi review, kiểm tra độ rõ nghĩa của tên trong ngữ cảnh, cách dòng và trách nhiệm của hàm hoặc module theo quy ước đã có.

# Quy ước code Bevy

- Trong code sinh hàng, cấm dùng `row_z` trong tên tọa độ Z. Dùng `z` hoặc tên nêu vai trò như `next_z`, `player_z`, `required_z` và `FIRST_GRASS_Z`.
- Với tọa độ, kích thước và khoảng cách trong thế giới game, có thể bỏ `_meters` khi đơn vị đã rõ, ví dụ `player_x`, `JUMP_HEIGHT` và `CAMERA_SNAP_DISTANCE`. Thời gian trong game mặc định tính bằng giây. Bỏ hậu tố đơn vị giây trong tên do dự án đặt, ví dụ `delta_time`, `elapsed` và `JUMP_DURATION`. Giữ nguyên tên API của thư viện. Dùng `_per_sec` cho tốc độ tính trên mỗi giây khi cần làm rõ đơn vị.
- Khi viết hoặc review code Rust, kiểm tra visibility của các khai báo bị ảnh hưởng, kể cả khi refactor làm thay đổi nơi sử dụng mà Clippy không cảnh báo. Đối chiếu các nơi truy cập, re-export và API cần giữ để chọn phạm vi hẹp nhất đủ dùng. Ưu tiên private, chỉ mở rộng bằng `pub(super)`, `pub(in …)`, `pub(crate)` hoặc `pub` khi cần. Nếu phát hiện quyền truy cập quá rộng, nêu phạm vi đề xuất và lý do.
- Tổ chức mỗi tính năng Bevy theo thư mục khi có nhiều loại khai báo. Đặt kiểu `Component` trong `components.rs`, kiểu `Resource` trong `resources.rs`, system trong `systems.rs`, system set trong `system_sets.rs`, state trong `states.rs` và message trong `messages.rs`. Dùng `mod.rs` để khai báo module, xuất API và đăng ký plugin khi module sở hữu plugin. Chỉ tạo file có nội dung cần dùng.
- Trong file định nghĩa `Plugin` (thường là `mod.rs`), chỉ viết các phương thức của trait `Plugin`. Đăng ký resource, message và system trực tiếp trong `build`. Không định nghĩa thêm hàm phụ hoặc system trong file này.
- Định nghĩa các `const` của mỗi tính năng trong `config.rs` cùng cấp với `systems.rs` và `components.rs` của tính năng đó.
- Xếp tham số trong chữ ký system theo nhóm `Commands` → `Res`/`ResMut` → `Query`/`Single`. Đặt đầu vào có vị trí do Bevy quy định, chẳng hạn `In<T>` hoặc `On<E>`, ở đầu chữ ký.
