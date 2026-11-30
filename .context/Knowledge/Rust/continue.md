---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# continue

**Mức độ:** Chưa đánh giá.

`continue` bỏ qua phần code còn lại của lần lặp hiện tại và chuyển sang lần lặp tiếp theo. Nó không kết thúc cả vòng lặp. Ví dụ, khi coin ở ngoài vùng nhặt, `continue` bỏ qua việc xóa và cộng điểm cho coin đó, rồi tiếp tục kiểm tra coin kế tiếp.

## Chuẩn bị

Cần Rust và `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Ví dụ là một chương trình độc lập, không cần Bevy: chép toàn bộ code của ví dụ vào `tmp/continue-example.rs`, rồi chạy `rustc --edition 2024 tmp/continue-example.rs -o tmp/continue-example && ./tmp/continue-example`.

## Ví dụ — Bỏ qua coin ở xa

Ví dụ chỉ xét khoảng cách theo một trục để tập trung vào vòng lặp. Coin ở 1.2 đơn vị bị bỏ qua; hai coin còn lại nằm trong phạm vi 0.8.

```rust
fn main() {
    let coin_distances = [0.5, 1.2, 0.3];
    for distance in coin_distances {
        if distance > 0.8 { continue; }
        println!("Nhặt coin cách {distance}");
    }
}
```

Chạy lệnh ở phần chuẩn bị. Kết quả dự kiến: in hai dòng cho `0.5` và `0.3`.

**Thử lỗi compiler:** chuyển `continue;` ra ngoài vòng `for`; Rust báo không thể dùng `continue` ngoài vòng lặp. Nếu bỏ `continue`, chương trình vẫn biên dịch nhưng in cả coin ở xa.

## Liên quan

- [[Knowledge/Rust/for|for]]: tạo vòng lặp duyệt từng coin; cần hiểu lượt lặp để hiểu `continue` bỏ qua phần nào.
- [[Knowledge/Rust/if|if]]: quyết định có bỏ qua coin đang xét hay không.
- [[Knowledge/Rust/break|break]]: kết thúc vòng lặp; khác với việc chuyển sang lượt tiếp theo của `continue`.
- [[Knowledge/Bevy/despawn|despawn]]: code game chỉ xếp lệnh xóa coin nếu không bỏ qua coin đó.
