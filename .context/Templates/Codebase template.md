---
type: template
tags:
  - domain/project
---
# Mẫu note codebase

Copy nội dung dưới đây vào một note mới trong `Codebase/`. Xóa frontmatter của file mẫu, dùng frontmatter bên dưới và thay các mục trong dấu `<...>` bằng nội dung thật. Chọn `type: decision` nếu ghi nhận một quyết định thiết kế có bằng chứng.

```yaml
---
type: codebase
tags:
  - domain/<domain>
  - topic/<topic>
source_paths:
  - <repository-relative-path>
verified_at: YYYY-MM-DD
---
```

# <Tên nội dung>

## Mục đích và hành vi

## Liên hệ

Liên kết tới note hoặc heading thực sự tồn tại và giải thích mối quan hệ.

## Nguồn và giới hạn kiểm tra

Nêu bằng chứng, phạm vi kiểm tra và điều chưa xác minh. Đối chiếu code khi thông tin có thể đã thay đổi.
