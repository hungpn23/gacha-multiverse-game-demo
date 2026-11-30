---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
  - topic/ownership
---
# Ownership

**Mức độ:** Chưa đánh giá. Ông đã xác nhận hoàn thành tuần đầu, nhưng chưa đánh giá riêng khái niệm này.

Ownership là cơ chế xác định ai chịu trách nhiệm đối với một giá trị. Với `String` trong ví dụ dưới đây, khi owner hợp lệ ra khỏi phạm vi, tài nguyên gắn với giá trị được dọn dẹp. Khi quyền sở hữu được chuyển, biến cũ không thể tiếp tục dùng giá trị đã chuyển.

## Điểm cần nhớ

Một giá trị có một owner tại một thời điểm; khi owner ra khỏi scope, Rust thực hiện việc dọn dẹp phù hợp với type đó. Quyền sở hữu có thể chuyển sang binding khác hoặc vào một function. Nếu type hỗ trợ `Copy`, phép gán thông thường tạo bản sao và binding cũ vẫn dùng được; với `String`, phép gán chuyển ownership.

Khi chỉ cần truy cập tạm thời, có thể mượn dữ liệu thay vì chuyển ownership. Khi thực sự cần thêm một `String` độc lập, có thể gọi `clone`. Không suy ra mọi lời gọi `clone` trên mọi type đều tạo bản sao sâu: hành vi cụ thể phụ thuộc type.

Điều kiện chung: có `rustc` trong `PATH`. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với ví dụ, copy **toàn bộ** khối code vào file `tmp/ownership.rs`, sau đó chạy một lệnh bên dưới. Ví dụ độc lập và không cần dependency ngoài thư viện chuẩn.

### Ví dụ — Chuyển quyền sở hữu

```rust
fn main() {
    let original = String::from("arena");
    let owner = original;
    println!("{owner}");
}
```

Chạy: `rustc tmp/ownership.rs -o tmp/ownership-demo && ./tmp/ownership-demo`. Kết quả: `arena`. Quyền sở hữu chuyển từ `original` sang `owner`.

**Thử gây lỗi:** thêm `println!("{original}");` sau khi chuyển. Compiler báo dùng giá trị đã bị move, thường là `E0382`.

## Liên hệ

- [[Knowledge/Rust/Move|Move]], [[Knowledge/Rust/Copy|Copy]] và [[Knowledge/Rust/Clone|Clone]]: phân biệt chuyển quyền sở hữu và các cách sao chép.
- [[Knowledge/Rust/Borrowing|Borrowing]] và [[Knowledge/Rust/Lifetime|Lifetime]]: cho phép truy cập dữ liệu mà không nhất thiết chuyển ownership; thời gian mượn phải phù hợp với dữ liệu được mượn.
