---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
  - topic/ownership
---
# Stack

**Mức độ** — Chưa đánh giá.

## Định nghĩa

Call stack lưu phần trạng thái cần giữ cho các lời gọi hàm đang hoạt động trên một luồng thực thi. Khi hàm A gọi hàm B, phần trạng thái của A vẫn cần để tiếp tục sau khi B trả về. Lời gọi B có thể dùng phần vùng nhớ ở đầu stack. Sau khi B trả về, phần stack dành cho B được tái sử dụng ở lời gọi sau.

Heap được quản lý theo từng lần cấp phát. Một vùng trên heap có thể sống lâu hơn lời gọi hàm đã tạo nó, miễn là quyền sở hữu được chuyển ra cho nơi còn sử dụng. Biến cục bộ cũng có thể được compiler giữ trong thanh ghi hoặc tối ưu bỏ, nên sơ đồ stack diễn tả mô hình hoạt động.

## Ví dụ độc lập

Ví dụ mô phỏng thứ tự khi `spawn_player` gọi `spawn_player_body`, rồi tiếp tục sau khi hàm con đã trả về.

Cần `rustc` hỗ trợ edition 2024. Từ root dự án, tạo `tmp/` nếu cần và lưu code vào `tmp/call-stack.rs`.

```rust
fn spawn_player_body() {
    let body_index = 1;
    println!("body: {body_index}");
}

fn spawn_player() {
    let player_id = 42;

    println!("before: {player_id}");
    spawn_player_body();
    println!("after: {player_id}");
}

fn main() {
    spawn_player();
}
```

Chạy `rustc --edition 2024 tmp/call-stack.rs -o tmp/call-stack && ./tmp/call-stack`. Kết quả theo thứ tự là `before: 42`, `body: 1`, `after: 42`. Ví dụ cho thấy thứ tự lời gọi. Nó không đo cách các biến được đặt trong bộ nhớ.

**Thử lỗi biên dịch.** Thêm `println!("{body_index}");` ngay sau `spawn_player_body();`. Compiler báo `E0425` vì tên `body_index` chỉ có trong phạm vi của hàm con.

## Liên hệ

- [[Knowledge/Rust/Stack frame|Stack frame]] mô tả phần trạng thái của một lời gọi cụ thể.
- [[Knowledge/Rust/Heap|Heap]] mô tả vùng nhớ được cấp phát độc lập với việc vào và ra khỏi hàm.
- [[Knowledge/Rust/Scope|Scope]] giải thích vì sao tên cục bộ chỉ được dùng ở nơi khai báo cho phép.

[The Rust Book về stack và heap](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#the-stack-and-the-heap)
