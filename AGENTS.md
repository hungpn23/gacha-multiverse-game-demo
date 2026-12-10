# Cách làm việc

Khi bắt đầu một task:

1. Đọc mục tiêu và điều kiện hoàn thành của task.
2. Kiểm tra codebase để tìm hành vi hoặc cách làm tương tự; ưu tiên sửa hoặc tái sử dụng phần phù hợp đã có.
3. Nếu codebase chưa có, tìm ví dụ tương tự trong `bevy/examples` để tham khảo cách làm hoặc ý tưởng; đối chiếu phiên bản ví dụ với phiên bản thực tế của dự án.
4. Mỗi task trên board phải kết thúc ở trạng thái chạy được dự án bằng `cargo run`.

## Khi agent viết code

- Agent triển khai phần được giao để ông đọc code, đặt câu hỏi và tự chỉnh sửa.
- Với mỗi scope có thay đổi code, đặt comment đánh số ngay trước các khối logic agent thêm hoặc sửa, bắt đầu bằng `1.`. Nối thứ tự qua các file khi cần để ông biết mở đoạn nào trước và lần theo luồng.
- Dùng cú pháp comment của ngôn ngữ, ví dụ `// 1. Lưu điểm đầu và điểm đáp.`. Mỗi số đánh dấu một bước có ý nghĩa. Giải thích lý do của bước khi nó giúp ông hiểu cách triển khai.
- Trước khi commit, rà diff và xóa toàn bộ comment dùng để đánh số, chỉ đường đọc hoặc mô tả các bước triển khai. Giữ comment giải thích ràng buộc hoặc lý do cần thiết khi bảo trì code.

## Quy ước code Bevy

- Định nghĩa các `const` của mỗi tính năng trong `config.rs` cùng cấp với `systems.rs` và `components.rs` của tính năng đó.
- Xếp tham số trong chữ ký system theo nhóm `Commands` → `Res`/`ResMut` → `Query`/`Single`. Đặt đầu vào có vị trí do Bevy quy định, chẳng hạn `In<T>` hoặc `On<E>`, ở đầu chữ ký.

# Báo cáo sau khi thay đổi code

Sau mỗi scope có thêm, sửa hoặc xóa code, báo cáo cho ông đủ bốn mục dưới đây, kể cả khi thay đổi chỉ một ký tự hoặc một dòng.

1. **Yêu cầu của bài toán.** Trình bày mục tiêu, ràng buộc và kết quả cần đạt theo thứ tự dễ theo dõi.
2. **Hướng giải quyết theo logic.** Mô tả luồng xử lý, điều kiện và kết quả của từng bước bằng lời dễ đọc.
3. **Cách triển khai trong codebase.** Chỉ ra file và phần code liên quan, vai trò của chúng trong giải pháp và cách đã kiểm tra kết quả. Trình bày ngắn gọn, nêu rõ phần chưa xác minh.
4. **Prompt để agent khác đánh giá.** Cung cấp prompt có thể sao chép và dùng ngay. Đưa vào prompt yêu cầu, hướng xử lý và vị trí thay đổi cụ thể từ ba mục trên. Yêu cầu agent đối chiếu diff với code liên quan, báo yêu cầu nào đã đạt, lỗi hoặc hành vi cũ bị ảnh hưởng, bằng chứng kiểm tra và phần chưa xác minh. Mỗi phát hiện cần chỉ rõ file, dòng và tác động.
