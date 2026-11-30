---
type: map
tags:
  - domain/rust
---
# Bản đồ học Rust

Các note được chuyển từ tài liệu tổng hợp; mỗi note có định nghĩa, một ví dụ độc lập và cách thử lỗi. `mastery` để trống khi chưa được ông đánh giá. Có thể học theo thứ tự nhóm dưới đây; mỗi note liên kết các khái niệm liên quan.

Ngày 27/11/2026, ông xác nhận đã hoàn thành giai đoạn làm quen ban đầu. Mốc này không thay thế đánh giá mức độ nắm từng kiến thức.

Các tên như `let`, `mut`, `fn`, `&str`, `pub`, `::`, `self` và `Self` được ghi kèm trong từng mục để dễ tìm.

## Cách chạy ví dụ

Mỗi ví dụ Rust thuần trong các note là một chương trình độc lập. Từ thư mục gốc dự án, tạo `tmp/` nếu cần bằng `mkdir -p tmp`, rồi copy toàn bộ ví dụ vào `tmp/rust-knowledge.rs` rồi chạy lệnh ngay dưới ví dụ: `rustc` biên dịch source, `--edition 2024` chọn edition, `-o` đặt tên file thực thi và `&&` chỉ chạy file đó nếu biên dịch thành công. Các ví dụ này dùng thư viện chuẩn và không cần sửa code dự án.

`rustc` không tự tải hoặc liên kết các dependency của Cargo. Khi học ví dụ phụ thuộc thư viện ngoài, làm theo hướng dẫn Cargo trong note tương ứng. Việc đặt một file `.rs` cạnh `main.rs` không tự biến file đó thành một chương trình Cargo có thể chạy.

## Bắt đầu và type

- [[Knowledge/Rust/main|main]]
- [[Knowledge/Rust/Function|Function]] — `fn`
- [[Knowledge/Rust/Parameter and argument|Parameter and argument]]
- [[Knowledge/Rust/Return|Return]] — `return`
- [[Knowledge/Rust/Unit|Unit]]
- [[Knowledge/Rust/Statement|Statement]]
- [[Knowledge/Rust/Comment|Comment]] — `//`, `/* ... */`
- [[Knowledge/Rust/Expression|Expression]]
- [[Knowledge/Rust/Macro|Macro]]
- [[Knowledge/Rust/println macro|println macro]] — `println!`
- [[Knowledge/Rust/format macro|format macro]] — `format!`
- [[Knowledge/Rust/Format string|Format string]] — `{}`, `{:?}`
- [[Knowledge/Rust/Binding|Binding]] — `let`
- [[Knowledge/Rust/Scope|Scope]]
- [[Knowledge/Rust/Shadowing|Shadowing]]
- [[Knowledge/Rust/Mutability|Mutability]] — `mut` trên binding
- [[Knowledge/Rust/Type|Type]]
- [[Knowledge/Rust/Type inference|Type inference]]
- [[Knowledge/Rust/i32|i32]]
- [[Knowledge/Rust/bool|bool]]

## Chuỗi và ownership

- [[Knowledge/Rust/String literal|String literal]] — string literal và `&'static str`
- [[Knowledge/Rust/String|String]]
- [[Knowledge/Rust/Heap|Heap]]
- [[Knowledge/Rust/String slice|String slice]] — `str`, `&str`
- [[Knowledge/Rust/UTF-8|UTF-8]]
- [[Knowledge/Rust/Ownership|Ownership]]
- [[Knowledge/Rust/Move|Move]]
- [[Knowledge/Rust/Copy|Copy]]
- [[Knowledge/Rust/Clone|Clone]]
- [[Knowledge/Rust/Reference|Reference]]
- [[Knowledge/Rust/Borrowing|Borrowing]] — `&`
- [[Knowledge/Rust/Mutable reference|Mutable reference]] — `&mut`
- [[Knowledge/Rust/Lifetime|Lifetime]]
- [[Knowledge/Rust/Static lifetime|Static lifetime]] — `'static`
- [[Knowledge/Rust/Dereference|Dereference]] — `*` khi truy cập dữ liệu

## Cấu trúc và tổ chức

- [[Knowledge/Rust/Tuple|Tuple]] — tuple và `.0`, `.1`
- [[Knowledge/Rust/Destructuring|Destructuring]]
- [[Knowledge/Rust/Array|Array]]
- [[Knowledge/Rust/Struct|Struct]]
- [[Knowledge/Rust/Enum|Enum]]
- [[Knowledge/Rust/Variant|Variant]]
- [[Knowledge/Rust/Trait|Trait]]
- [[Knowledge/Rust/Debug|Debug]]
- [[Knowledge/Rust/Display|Display]]
- [[Knowledge/Rust/Generic|Generic]]
- [[Knowledge/Rust/Impl|Impl]] — `impl`
- [[Knowledge/Rust/Method|Method]]
- [[Knowledge/Rust/Associated function|Associated function]]
- [[Knowledge/Rust/self receiver|self receiver]] — `self`, `&self`, `&mut self`
- [[Knowledge/Rust/Self type|Self type]] — `Self`
- [[Knowledge/Rust/Attribute|Attribute]] — `#[...]`
- [[Knowledge/Rust/derive|derive]] — `#[derive(...)]`
- [[Knowledge/Rust/Module|Module]]
- [[Knowledge/Rust/Path|Path]] — `::`
- [[Knowledge/Rust/use|use]]
- [[Knowledge/Rust/Glob import|Glob import]] — `*` trong import
- [[Knowledge/Rust/Visibility|Visibility]] — `pub`

## Điều khiển và hàm như giá trị

- [[Knowledge/Rust/if|if]]
- [[Knowledge/Rust/for|for]] — `for`, `in`
- [[Knowledge/Rust/break|break]]
- [[Knowledge/Rust/Function pointer|Function pointer]] — `fn()` như type
- [[Knowledge/Rust/Method chaining|Method chaining]]

## Áp dụng vào codebase

- [[Maps/Bevy foundations|Kiến thức nền Bevy]]: tổng quan các thành phần cơ bản dùng khi đọc code dự án.
- [[Maps/Project map|Project map]] liên kết tổng quan và các note của dự án.
