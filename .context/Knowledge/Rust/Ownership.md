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

Ownership là cơ chế xác định ai chịu trách nhiệm đối với một giá trị. Với `String` trong các ví dụ dưới đây, khi owner hợp lệ ra khỏi phạm vi, tài nguyên gắn với giá trị được dọn dẹp. Khi quyền sở hữu được chuyển, biến cũ không thể tiếp tục dùng giá trị đã chuyển.

## Điểm cần nhớ

Một giá trị có một owner tại một thời điểm; khi owner ra khỏi scope, Rust thực hiện việc dọn dẹp phù hợp với type đó. Quyền sở hữu có thể chuyển sang binding khác hoặc vào một function. Nếu type hỗ trợ `Copy`, phép gán thông thường tạo bản sao và binding cũ vẫn dùng được; với `String`, phép gán chuyển ownership.

Khi chỉ cần truy cập tạm thời, có thể mượn dữ liệu thay vì chuyển ownership. Khi thực sự cần thêm một `String` độc lập, có thể gọi `clone`. Không suy ra mọi lời gọi `clone` trên mọi type đều tạo bản sao sâu: hành vi cụ thể phụ thuộc type.

Điều kiện chung: có `rustc` trong `PATH`. Từ thư mục gốc dự án, tạo thư mục `tmp/` nếu chưa có bằng `mkdir -p tmp`. Với mỗi ví dụ, copy **toàn bộ** khối code vào file `tmp/ownership.rs`, sau đó chạy một lệnh bên dưới. Các ví dụ độc lập và không cần dependency ngoài thư viện chuẩn.

### Ví dụ 1 — Chuyển quyền sở hữu

```rust
fn main() {
    let original = String::from("arena");
    let owner = original;
    println!("{owner}");
}
```

Chạy: `rustc tmp/ownership.rs -o tmp/ownership-demo && ./tmp/ownership-demo`. Kết quả: `arena`. Quyền sở hữu chuyển từ `original` sang `owner`.

**Thử gây lỗi:** thêm `println!("{original}");` sau khi chuyển. Compiler báo dùng giá trị đã bị move, thường là `E0382`.

### Ví dụ 2 — Truyền vào hàm

```rust
fn announce(name: String) {
    println!("Hello, {name}");
}

fn main() {
    let player = String::from("Cò");
    announce(player);
}
```

Chạy: `rustc tmp/ownership.rs -o tmp/ownership-demo && ./tmp/ownership-demo`. Kết quả: `Hello, Cò`. Hàm nhận quyền sở hữu của chuỗi.

**Thử gây lỗi:** thêm `println!("{player}");` sau `announce(player);`. Compiler báo chuỗi đã được chuyển vào hàm. Nếu chỉ cần đọc, xem phần borrowing trong tài liệu liên quan.

### Ví dụ 3 — Trả quyền sở hữu từ hàm

```rust
fn create_name() -> String {
    let name = String::from("player");
    name
}

fn main() {
    let player = create_name();
    println!("{player}");
}
```

Chạy: `rustc tmp/ownership.rs -o tmp/ownership-demo && ./tmp/ownership-demo`. Kết quả: `player`. Giá trị được trả về và `player` nhận quyền sở hữu.

**Thử gây lỗi:** sửa chữ ký thành `fn create_name() -> &String` và dòng cuối của hàm thành `&name`. Compiler từ chối trả reference tới biến cục bộ vì dữ liệu không còn sống sau khi hàm kết thúc; lỗi cụ thể phụ thuộc phiên bản compiler.

## Liên hệ

- [[Knowledge/Rust/Move|Move]], [[Knowledge/Rust/Copy|Copy]] và [[Knowledge/Rust/Clone|Clone]]: phân biệt chuyển quyền sở hữu và các cách sao chép.
- [[Knowledge/Rust/Borrowing|Borrowing]] và [[Knowledge/Rust/Lifetime|Lifetime]]: cho phép truy cập dữ liệu mà không nhất thiết chuyển ownership; thời gian mượn phải phù hợp với dữ liệu được mượn.

## Tự kiểm tra

1. Tại sao không thể dùng `original` sau khi chuyển sang `owner` ở ví dụ 1?
2. Sửa ví dụ 2 để hàm chỉ đọc tên và sau đó vẫn in được `player` trong `main`.
3. Giải thích tại sao ví dụ 3 trả `String` được, còn trả reference tới `name` cục bộ thì không.
