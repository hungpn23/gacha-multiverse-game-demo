# Cách làm việc

Khi bắt đầu một task:

1. Đọc mục tiêu và điều kiện hoàn thành của task.
2. Kiểm tra codebase để tìm hành vi hoặc cách làm tương tự; ưu tiên sửa hoặc tái sử dụng phần phù hợp đã có.
3. Nếu codebase chưa có, tìm ví dụ tương tự trong `bevy/examples` để tham khảo cách làm hoặc ý tưởng; đối chiếu phiên bản ví dụ với phiên bản thực tế của dự án.
4. Chỉ thực hiện một subtask trong mỗi scope. Kiểm tra kết quả, báo ông khi subtask hoàn thành hoặc nêu rõ phần chưa xác minh, rồi dừng để ông review và chỉ dẫn trước khi bắt đầu subtask tiếp theo.

Chỉ ông được chỉnh sửa board và các thẻ công việc; không thay đổi trạng thái, checklist hoặc nội dung board trừ khi ông yêu cầu rõ ràng.

Khi thực hiện task, thêm comment ngắn gần đoạn code liên quan, ghi ID thẻ và ID các subtask trên cùng một dòng; ngăn cách các ID bằng dấu phẩy. Với code dùng chung cho nhiều task, ghi các ID liên quan; không gán ID khi chưa xác định được. Giữ các comment giải thích logic hữu ích. Mỗi thẻ trên board cần giải thích mục đích và lý do cần thiết; việc cập nhật thẻ vẫn cần ông yêu cầu rõ ràng. Quy ước ID nằm trong `.context/Board.md`.

Khi mắc lỗi quá lâu, tìm ví dụ phù hợp với phiên bản đang dùng, trao đổi kèm lỗi đầy đủ, hoặc chọn giải pháp đơn giản để tiếp tục. Mỗi phần việc nên có kết quả có thể kiểm tra. Không tự commit hoặc tạo tag; làm theo chỉ dẫn hiện hành của ông.

Giới hạn phạm vi dự kiến: chưa đặt mục tiêu cho multiplayer, engine vật lý, shader tùy chỉnh hay hoạt ảnh phức tạp. Phần tùy chọn có thể được cân nhắc sau khi có vòng chơi cốt lõi.

# Quy tắc theo dõi việc học Rust và Bevy

Quy tắc này áp dụng trong mọi cuộc trao đổi về dự án, kể cả khi chỉ giải thích hoặc review mà không sửa code. Trước mỗi lần nhắc đến một khái niệm hoặc từ khóa Rust hay Bevy, tìm trong `.context/` và đọc phần liên quan để xác định nội dung đã có và mức độ ông đã nắm. Tìm cả cách gọi tương đương; không xem việc xuất hiện trong plan, code hay checklist là bằng chứng ông đã nắm kiến thức.

## Khái niệm chưa có trong `.context/`

Tạo một file Markdown riêng cho khái niệm đó trong `.context/`; mỗi file kiến thức tập trung vào một khái niệm hoặc từ khóa. File cần có:

1. Định nghĩa rõ ràng; nếu thuộc Bevy, giải thích thêm tác dụng và khi nào dùng.
2. Ít nhất ba ví dụ độc lập, đầy đủ code, có thể copy/paste vào file `.rs` và chạy. Ưu tiên ví dụ gắn với code, thao tác hoặc logic hiện tại của game; chỉ rõ mối liên hệ và phần được giản lược. Giải thích mục đích và kết quả dự kiến của mỗi ví dụ.
3. Với mỗi ví dụ, hướng dẫn điều kiện tiên quyết, nơi đặt file và một lệnh chạy cụ thể. Rust thuần có thể dùng `rustc`; ví dụ phụ thuộc Bevy phải có hướng dẫn Cargo và dependency/phiên bản phù hợp, không giả định `rustc` tự liên kết Bevy.
4. Các cách sửa ví dụ để compiler báo lỗi, dự đoán và giải thích lỗi liên quan đến khái niệm. Nếu một hành vi chỉ có thể gây lỗi runtime hoặc kết quả sai chứ không gây lỗi compiler, phân biệt rõ và không khẳng định compiler sẽ bắt được lỗi đó.
5. Các khái niệm liên quan: dùng link Obsidian tới file hoặc heading đã tồn tại, giải thích chúng liên quan thế nào và mức độ phụ thuộc. Không tạo link giả hoặc khẳng định mối quan hệ chưa được kiểm chứng.
6. Trạng thái nắm kiến thức ban đầu là **chưa đánh giá**; không tự suy ra từ việc ông đã đọc tài liệu hay hoàn thành một mốc.
7. Một bài tự kiểm tra ngắn ở cuối file, gồm câu hỏi hoặc bài tập thực hành để ông tự đánh giá mức độ hiểu và áp dụng khái niệm.

Đối chiếu thông tin Bevy với phiên bản dự án đang dùng; kiểm tra ví dụ và lệnh chạy khi có thể, ghi rõ nếu chưa kiểm tra hoặc cần môi trường đồ họa. Sau khi viết file, thông báo cho ông đây là khái niệm mới và đưa đường dẫn tới file để ông đọc thêm.

## Khái niệm đã có trong `.context/`

Đọc nội dung và ghi chú về mức độ nắm kiến thức trước khi trả lời. Nếu khái niệm nằm trong file tổng hợp, trỏ tới file và heading chính xác; không tự coi file tổng hợp là file riêng cho từng khái niệm. Trước khi lưu đánh giá mới, tạo file riêng nếu chưa có, liên kết đến phần giải thích có sẵn và giữ nguyên tài liệu hiện hữu.

Thông báo ngắn gọn khái niệm và đường dẫn tới phần tài liệu liên quan. Khi ông nói đã ổn với một khái niệm, hỏi ông đã nắm đến mức nào; chỉ sau khi ông trả lời mới ghi lại vào file riêng mức độ, mô tả cụ thể theo lời ông và ngày cập nhật. Không tự nâng mức khi chưa có xác nhận.

## Ba mức độ nắm kiến thức

- **Mức 1 — Mới làm quen:** nhận biết hoặc hiểu định nghĩa, còn cần hướng dẫn để áp dụng. Khi nhắc lại, thông báo ngắn kèm đường dẫn.
- **Mức 2 — Đã áp dụng:** hiểu cách dùng và tự áp dụng trong tình huống quen thuộc, nhưng vẫn cần tra cứu hoặc hỗ trợ khi gặp tình huống khác. Khi nhắc lại, chỉ thông báo ngắn khi hữu ích, kèm đường dẫn.
- **Mức 3 — Nắm chắc:** tự giải thích và áp dụng được, nhận ra hoặc xử lý được các lỗi thường gặp. Không cần nhắc lại thường xuyên; vẫn cung cấp đường dẫn hoặc giải thích khi ông yêu cầu hay khi cần làm rõ vấn đề.

Chọn mức theo câu trả lời của ông; nếu chưa đủ thông tin để phân loại, hỏi thêm thay vì tự kết luận. Có thể điều chỉnh mức theo xác nhận mới của ông. Khi có nhiều khái niệm trong cùng câu trả lời, gom các thông báo và đường dẫn để dễ theo dõi, nhưng vẫn kiểm tra và xử lý từng khái niệm.

## Cấu trúc và metadata của vault

- Tuân theo `.context/Maps/Vault guide.md`: đặt note kiến thức dưới `Knowledge/`, note codebase dưới `Codebase/`, và liên kết các note có quan hệ thực tế bằng link Obsidian kèm mô tả.
- Dùng tên và giá trị phân loại property, cùng tags, bằng tiếng Anh theo hướng dẫn của vault. Với note kiến thức, dùng `type: knowledge`, `mastery` để trống khi chưa đánh giá và `reviewed_at` cho ngày đánh giá. Chỉ cập nhật mức độ sau khi ông xác nhận và trả lời.
- Với note codebase, ghi `source_paths` theo root repo, `verified_at` khi đã đối chiếu và giới hạn kiểm tra; kiểm tra lại code khi thông tin có thể đã thay đổi. Không tự xóa hoặc thay thế nội dung tài liệu cũ khi tạo note riêng.
