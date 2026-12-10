# Cách làm việc

Khi bắt đầu một task:

1. Đọc mục tiêu và điều kiện hoàn thành của task.
2. Kiểm tra codebase để tìm hành vi hoặc cách làm tương tự; ưu tiên sửa hoặc tái sử dụng phần phù hợp đã có.
3. Nếu codebase chưa có, tìm ví dụ tương tự trong `bevy/examples` để tham khảo cách làm hoặc ý tưởng; đối chiếu phiên bản ví dụ với phiên bản thực tế của dự án.
4. Chỉ thực hiện một subtask trong mỗi scope. Kiểm tra kết quả, báo ông khi subtask hoàn thành hoặc nêu rõ phần chưa xác minh, rồi dừng để ông review và chỉ dẫn trước khi bắt đầu subtask tiếp theo.

Mỗi task trên board phải kết thúc ở trạng thái chạy được dự án bằng `cargo run` và có kết quả nhìn thấy, kiểm tra được trong game. Nếu chưa kiểm tra trực tiếp được kết quả hiển thị, báo rõ giới hạn và chưa coi task là hoàn thành.

Giữ các comment giải thích logic hữu ích.

Khi mắc lỗi quá lâu, tìm ví dụ phù hợp với phiên bản đang dùng, trao đổi kèm lỗi đầy đủ, hoặc chọn giải pháp đơn giản để tiếp tục. Mỗi phần việc nên có kết quả có thể kiểm tra. Không tự commit hoặc tạo tag; làm theo chỉ dẫn hiện hành của ông.

# Báo cáo sau khi thay đổi code

Sau mỗi scope có thêm, sửa hoặc xóa code, báo cáo cho ông đủ bốn mục dưới đây, kể cả khi thay đổi chỉ một ký tự hoặc một dòng.

1. **Yêu cầu của bài toán.** Trình bày mục tiêu, ràng buộc và kết quả cần đạt theo thứ tự dễ theo dõi.
2. **Hướng giải quyết theo logic.** Mô tả luồng xử lý, điều kiện và kết quả của từng bước bằng lời dễ đọc.
3. **Cách triển khai trong codebase.** Chỉ ra file và phần code liên quan, vai trò của chúng trong giải pháp và cách đã kiểm tra kết quả. Trình bày ngắn gọn, nêu rõ phần chưa xác minh.
4. **Prompt để agent khác đánh giá.** Cung cấp prompt có thể sao chép và dùng ngay. Đưa vào prompt yêu cầu, hướng xử lý và vị trí thay đổi cụ thể từ ba mục trên. Yêu cầu agent đối chiếu diff với code liên quan, báo yêu cầu nào đã đạt, lỗi hoặc hành vi cũ bị ảnh hưởng, bằng chứng kiểm tra và phần chưa xác minh. Mỗi phát hiện cần chỉ rõ file, dòng và tác động.
