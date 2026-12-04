---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
  - topic/ownership
---
# Stack frame

**Mức độ** — Chưa đánh giá.

## Định nghĩa

Stack frame là phần stack mà một lời gọi hàm sử dụng để giữ trạng thái. Tùy chương trình và cách compiler sinh mã, frame có thể chứa chỗ cho biến cục bộ, đối số, thanh ghi cần lưu hoặc thông tin giúp quay về hàm gọi. Stack pointer là thanh ghi biểu diễn vị trí đầu stack hiện tại. Khi cần frame, mã máy có thể dịch stack pointer để dành chỗ và phục hồi nó khi trả về.

Ở `spawn_player_body`, tham số `mesh: &Handle<Mesh>` chỉ đến handle cục bộ `cube_mesh` của `spawn_player`. Chính mesh đã được đưa vào `Assets<Mesh>` trước khi lời gọi này diễn ra. Tương tự, một tham số tham chiếu có thể giữ địa chỉ của dữ liệu ở một frame khác hoặc ở heap.

## Ví dụ độc lập

Ví dụ thay handle ở hàm gọi bằng một điểm số và thay hàm nhận handle bằng `reset`. Hai lần in địa chỉ của điểm số cho thấy hàm con sửa đúng vị trí mà hàm gọi đang sở hữu.

Cần `rustc` hỗ trợ edition 2024. Từ root dự án, tạo `tmp/` nếu cần và lưu code vào `tmp/stack-frame.rs`.

```rust
fn reset(score: &mut i32) {
    let default_score = 0;

    println!("reset  đích    {score:p}");
    println!("reset  cục bộ  {:p}", &default_score);
    *score = default_score;
}

fn main() {
    let mut score = 7;

    println!("main   đích    {:p}", &score);
    reset(&mut score);
    println!("main   số      {score}");
}
```

Chạy `rustc --edition 2024 tmp/stack-frame.rs -o tmp/stack-frame && ./tmp/stack-frame`. Hai dòng ghi `đích` in cùng địa chỉ trong một lần chạy. `default_score` có địa chỉ riêng và giá trị cuối của `score` là `0`. Địa chỉ cụ thể có thể thay đổi ở lần chạy khác.

**Thử lỗi biên dịch.** Đổi `reset(&mut score)` thành `reset(&score)`. Compiler báo `E0308` vì hàm yêu cầu quyền truy cập có thể sửa.

## Quan sát stack frame trong mã máy

Từ cùng file ví dụ, chạy `rustc --edition 2024 -C opt-level=0 -C force-frame-pointers=yes --emit=asm tmp/stack-frame.rs -o tmp/stack-frame.s`. Trên bản biên dịch thử với Rust 1.100.0 cho macOS ARM64, đầu hàm `reset` có lệnh `sub sp, sp, #128`, dành 128 byte bằng cách dịch stack pointer. Gần cuối có `str w8, [x9]` ghi số vào địa chỉ mà hàm nhận từ hàm gọi. Trước khi trả về, `add sp, sp, #128` khôi phục stack pointer.

Các lệnh và kích thước cụ thể phụ thuộc vào bản biên dịch. Việc in địa chỉ trong ví dụ cũng làm tăng phần trạng thái mà hàm cần giữ.

## Liên hệ

- [[Knowledge/Rust/Stack|Stack]] giải thích thứ tự tồn tại của nhiều lời gọi.
- [[Knowledge/Rust/Mutable reference|Mutable reference]] giải thích cách sửa giá trị của hàm gọi qua tham chiếu.
- [[Knowledge/Rust/Heap|Heap]] giúp phân biệt vùng nhớ do lời gọi tạm dùng với vùng cấp phát do đối tượng sở hữu.
