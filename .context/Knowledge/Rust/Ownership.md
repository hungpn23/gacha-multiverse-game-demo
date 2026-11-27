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

Điều kiện chung: có `rustc` trong `PATH`. Với mỗi ví dụ, copy **toàn bộ** khối code vào file `/tmp/ownership.rs`, sau đó chạy một lệnh bên dưới. Các ví dụ độc lập và không cần dependency ngoài thư viện chuẩn.

### Ví dụ 1 — Chuyển quyền sở hữu

```rust
fn main() {
    let original = String::from("arena");
    let owner = original;
    println!("{owner}");
}
```

Chạy: `rustc /tmp/ownership.rs -o /tmp/ownership-demo && /tmp/ownership-demo`. Kết quả: `arena`. Quyền sở hữu chuyển từ `original` sang `owner`.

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

Chạy: `rustc /tmp/ownership.rs -o /tmp/ownership-demo && /tmp/ownership-demo`. Kết quả: `Hello, Cò`. Hàm nhận quyền sở hữu của chuỗi.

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

Chạy: `rustc /tmp/ownership.rs -o /tmp/ownership-demo && /tmp/ownership-demo`. Kết quả: `player`. Giá trị được trả về và `player` nhận quyền sở hữu.

**Thử gây lỗi:** sửa chữ ký thành `fn create_name() -> &String` và dòng cuối của hàm thành `&name`. Compiler từ chối trả reference tới biến cục bộ vì dữ liệu không còn sống sau khi hàm kết thúc; lỗi cụ thể phụ thuộc phiên bản compiler.

## Liên hệ

- [[Learn#6. Ownership, move, copy và clone|Ownership, move, copy và clone]]: giải thích thêm sự khác nhau giữa chuyển, sao chép và tạo bản sao độc lập.
- [[Learn#7. Borrowing, `&`, `&mut` và lifetime|Borrowing và lifetime]]: cho phép truy cập dữ liệu mà không nhất thiết chuyển ownership; thời gian mượn phải phù hợp với dữ liệu được mượn.
- [[Codebase/Overview/Hello application|Hello application]]: ví dụ hiện tại tạo giá trị tên rồi đưa nó vào cấu trúc được truyền khi tạo entity.

## Tự kiểm tra

1. Tại sao không thể dùng `original` sau khi chuyển sang `owner` ở ví dụ 1?
2. Sửa ví dụ 2 để hàm chỉ đọc tên và sau đó vẫn in được `player` trong `main`.
3. Giải thích tại sao ví dụ 3 trả `String` được, còn trả reference tới `name` cục bộ thì không.
