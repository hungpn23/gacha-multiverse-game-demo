---
type: map
tags:
  - domain/project
---
# Vault guide

## Phạm vi và thư mục

- `Knowledge/Rust/`, `Knowledge/Bevy/`, `Knowledge/Game-Development/`: note kiến thức, một khái niệm mỗi file.
- `Codebase/Overview/`, `Codebase/Features/`, `Codebase/Decisions/`: tổng quan, tính năng/luồng và quyết định đã được kiểm chứng.
- `Maps/`: mục lục và hướng dẫn. Điểm bắt đầu: [[Maps/Project map|Project map]].
- `Templates/`: mẫu note dùng khi cần; không coi mẫu là kiến thức đã học.
- `Overview.md`: tổng quan, tài nguyên và nhật ký. `Board.md` và `Board Cards/`: board Folia cùng các thẻ công việc. `Learn.md`: tài liệu học tổng hợp hiện hữu. Khi tách kiến thức, thêm note riêng và liên kết đến phần liên quan, không tự xóa nội dung cũ.

Chỉ tạo file khi có nội dung thực tế. Một số thư mục có thể chưa hiện trong Git cho đến khi có file. Mỗi note codebase ghi nguồn là đường dẫn tính từ root repo, ngày đã đối chiếu và giới hạn xác minh. Code ở ngoài vault, nên đường dẫn nguồn dùng để tìm file; graph chủ yếu thể hiện quan hệ giữa các note trong vault.

## Metadata và tags

Dùng tên property và giá trị phân loại bằng tiếng Anh nhất quán:

- `type`: `knowledge`, `codebase`, `decision`, `map`, `journal` hoặc `template`.
- `mastery`: số `1`, `2`, `3`, hoặc để trống nếu chưa đánh giá. Chỉ cập nhật theo xác nhận của ông; `reviewed_at` ghi ngày đánh giá.
- `source_paths`: danh sách đường dẫn nguồn tính từ root repo; `verified_at` ghi ngày đối chiếu code.
- `tags`: chủ đề có thể giao nhau, ví dụ `domain/rust`, `domain/bevy`, `domain/project`, `topic/ownership`, `topic/application`. Không tạo tag theo từng file khi một link đã thể hiện quan hệ cụ thể.

Dùng link `[[...]]` tới note hoặc heading có thật và viết rõ quan hệ bằng một câu. Đường kẻ của graph thể hiện có liên kết, nhưng không tự biểu diễn loại quan hệ. Mức độ nắm kiến thức không suy ra từ việc note có tồn tại.

## Tìm kiếm và graph

Ví dụ trong ô Search:

- `path:"Knowledge/" [mastery:1]`: note kiến thức được đánh giá mức 1.
- `[type:knowledge] [mastery:null]`: note kiến thức có property mức độ để trống.
- `path:"Codebase/" tag:#domain/bevy`: note codebase mang tag tương ứng.
- `tag:#domain/rust`: các note mang tag đó.

Graph view đã được cấu hình các nhóm sau trong `.obsidian/graph.json`. Có thể mở Graph view → Settings → Groups để xem hoặc đổi màu:

- `path:"Knowledge/"`
- `path:"Codebase/"`
- `path:"Maps/"`
- `path:"Templates/"`

Mở local graph từ note đang đọc để xem những note xung quanh; điều chỉnh depth để xem xa hơn. Có thể lọc thêm bằng cùng cú pháp Search. Dùng Bases để tạo bảng theo `type`, `mastery`, `reviewed_at` hoặc `verified_at` khi số lượng note tăng; dữ liệu vẫn nằm trong Markdown.

Cấu hình nhóm đã được ghi vào file, nhưng chưa kiểm tra trực quan trong Obsidian. Nếu ứng dụng đang mở chưa nhận thay đổi, hãy tải lại vault và kiểm tra lại Groups.
