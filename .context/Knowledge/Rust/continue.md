---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# continue

**Mức độ:** Chưa đánh giá.

`continue` bỏ qua phần code còn lại của lần lặp hiện tại và chuyển sang lần lặp tiếp theo. Nó không kết thúc cả vòng lặp. Trong game, khi coin ở ngoài vùng nhặt, `continue` bỏ qua việc xóa và cộng điểm cho coin đó, rồi tiếp tục kiểm tra coin kế tiếp.

## Chuẩn bị

Cần Rust và `rustc` hỗ trợ edition 2024. Từ root repo chạy `mkdir -p tmp`. Mỗi ví dụ là một chương trình độc lập, không cần Bevy: chép toàn bộ code của ví dụ vào `tmp/continue-example.rs`, rồi chạy `rustc --edition 2024 tmp/continue-example.rs -o tmp/continue-example && ./tmp/continue-example`.

## Ví dụ 1 — Bỏ qua coin ở xa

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

## Ví dụ 2 — Cộng điểm cho từng coin ở gần

Code giản lược phần nhặt coin hiện tại: hai coin ở gần cho hai điểm.

```rust
fn main() {
    let coin_distances = [0.7, 1.1, 0.2];
    let mut score = 0;
    for distance in coin_distances {
        if distance > 0.8 { continue; }
        score += 1;
    }
    println!("Điểm: {score}");
}
```

Chạy lệnh ở phần chuẩn bị. Kết quả dự kiến: `Điểm: 2`.

**Thử lỗi compiler:** bỏ `mut` khỏi `score`; Rust không cho thay đổi giá trị. Nếu đổi ngưỡng thành `1.5`, code vẫn biên dịch nhưng điểm sẽ là 3.

## Ví dụ 3 — Coin ở xa không ngăn việc kiểm tra coin sau

Coin đầu tiên ở xa nhưng coin thứ hai nằm trong phạm vi nhặt. Đây là lý do dùng `continue` trong vòng duyệt coin của game.

```rust
fn main() {
    let coin_distances = [2.0, 0.4];
    for distance in coin_distances {
        if distance > 0.8 { continue; }
        println!("Nhặt coin cách {distance}");
    }
}
```

Chạy lệnh ở phần chuẩn bị. Kết quả dự kiến: `Nhặt coin cách 0.4`. Nếu thay `continue` bằng `break`, code vẫn biên dịch nhưng dừng ngay ở coin đầu, nên không kiểm tra coin thứ hai.

**Thử lỗi compiler:** thay điều kiện bằng `if distance`; Rust yêu cầu điều kiện `if` là kiểu boolean, trong khi `distance` là số.

## Liên quan

- [[Knowledge/Rust/for|for]]: tạo vòng lặp duyệt từng coin; cần hiểu lượt lặp để hiểu `continue` bỏ qua phần nào.
- [[Knowledge/Rust/if|if]]: quyết định có bỏ qua coin đang xét hay không.
- [[Knowledge/Rust/break|break]]: kết thúc vòng lặp; khác với việc chuyển sang lượt tiếp theo của `continue`.
- [[Knowledge/Bevy/despawn|despawn]]: code game chỉ xếp lệnh xóa coin nếu không bỏ qua coin đó.

## Tự kiểm tra

1. Nếu coin đầu tiên ở xa và coin thứ hai ở gần, `continue` có bỏ qua coin thứ hai không?
2. Thay `continue` bằng `break` trong ví dụ 3 rồi dự đoán và kiểm tra kết quả.
3. Trong ví dụ 2, coin cách đúng 0.8 có được tính điểm không? Vì sao?
