---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# f32::min

**Mức độ:** Chưa đánh giá.

## Định nghĩa

Với hai số `f32` hữu hạn, `value.min(limit)` trả về số nhỏ hơn trong `value` và `limit`. Đặt `limit` là `1.0` thì mọi giá trị lớn hơn `1.0` được đưa về `1.0`, còn các giá trị nhỏ hơn giữ nguyên, kể cả số âm. Phương thức này trả về giá trị để sử dụng tiếp và không sửa biến đầu vào. Nếu cần đặt cả giới hạn dưới và trên, `value.clamp(lower, upper)` áp dụng cả hai giới hạn.

Trong `src/player.rs`, game chia thời gian đã trôi qua của cú nhảy cho thời lượng `0.12` giây, rồi gọi `.min(1.0)`. Một lượt cập nhật có thể đưa tổng thời gian từ dưới `0.12` giây lên trên `0.12` giây. Phép giới hạn giữ tiến độ ở `1.0` trong lượt cập nhật đó.

## Ví dụ — Giới hạn tiến độ cú nhảy

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc của repo, chạy `mkdir -p tmp`, rồi lưu toàn bộ ví dụ vào `tmp/hop-progress-example.rs`. Ví dụ dùng ba giá trị thời gian có sẵn để minh họa phép tính của game và chạy độc lập với cửa sổ game.

```rust
fn main() {
    const HOP_DURATION: f32 = 0.12;
    let samples: [f32; 3] = [0.06, 0.12, 0.15];

    for elapsed in samples {
        let ratio = elapsed / HOP_DURATION;
        let progress = ratio.min(1.0);

        println!("{elapsed:.2} s → tỷ lệ {ratio:.2}, tiến độ {progress:.2}");
    }
}
```

Chạy `rustc --edition 2024 tmp/hop-progress-example.rs -o tmp/hop-progress-example && ./tmp/hop-progress-example`.

Kết quả dự kiến:

```text
0.06 s → tỷ lệ 0.50, tiến độ 0.50
0.12 s → tỷ lệ 1.00, tiến độ 1.00
0.15 s → tỷ lệ 1.25, tiến độ 1.00
```

Với `0.15` giây, `ratio` vẫn là `1.25` khi được in và `progress` nhận `1.0`. Ví dụ đã được biên dịch và chạy với `rustc` trong thư mục tạm.

## Thử lỗi biên dịch

Thay `ratio.min(1.0)` bằng `ratio.min(1)` hoặc `ratio.min("1.0")`. Cả hai cho lỗi `E0308` vì phương thức cần đối số kiểu `f32`, trong khi `1` là số nguyên và `"1.0"` là chuỗi.

Thử đặt phần tử đầu tiên của `samples` thành `-0.06` để phân biệt lỗi kiểu và kết quả của phép tính. Code vẫn biên dịch và cho tiến độ `-0.50` vì `.min(1.0)` chỉ giới hạn phía trên. Trong game, thời gian bắt đầu ở `0.0` và tăng theo thời gian cập nhật.

## Liên hệ

- [[Knowledge/Rust/f32|f32]] giải thích kiểu của thời gian và của giá trị trả về trong ví dụ.
- [[Knowledge/Rust/Method|Method]] giải thích cách đọc `ratio.min(1.0)`, trong đó `ratio` là giá trị nhận lời gọi.
- [[Knowledge/Rust/clamp|clamp]] dùng khi bài toán cần giới hạn theo cả hai đầu của một khoảng.
- [[Codebase/Review theo task/05 - Nhảy theo ô và nhận lệnh liên tiếp|Nhảy theo ô và nhận lệnh liên tiếp]] có ví dụ dùng tiến độ để tính vị trí và độ cao trong lúc nhảy.
