---
type: codebase
tags:
  - domain/bevy
  - topic/application
source_paths:
  - src/main.rs
verified_at: 2026-11-27
---
# Hello application

Note mô tả code đã đọc tại `src/main.rs` tính đến ngày kiểm tra; cần đối chiếu lại file khi code thay đổi. Đường dẫn tính từ root repo, bên ngoài vault `.context`.

## Hành vi

Ứng dụng đăng ký `HelloPlugin`. Khi khởi động, chương trình tạo ba người. Trong vòng cập nhật, nó đổi tên Elaina Proctor thành Elaina Hume và cứ khoảng hai giây in lời chào cho những người có tên. Không dựa vào thứ tự lời chào.

## Liên hệ

- [[Knowledge/Rust/Ownership|Ownership]]: chuỗi được tạo rồi đưa vào `Name`, sau đó giá trị này được truyền khi tạo entity.
- [[Learn#17. Đọc `main.rs` hiện tại từ trên xuống|Giải thích code hiện tại]]: mô tả chi tiết các phần của chương trình và ý nghĩa của chúng.
- [[Maps/Project map|Project map]]: điểm bắt đầu để duyệt ghi chú của dự án.

## Giới hạn kiểm tra

Mô tả dựa trên đọc code và tài liệu hiện có; trong lần lập note này chưa chạy ứng dụng hoặc kiểm tra cửa sổ.
