---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/game-development
---
# Frame — khung hình

**Mức độ:** Chưa đánh giá.

## Frame là gì?

Một **frame** là một hình ảnh trong chuỗi hình ảnh được tạo ra hoặc hiển thị liên tiếp. Hãy tưởng tượng phim hoạt hình: mỗi tấm hình có vị trí nhân vật hơi khác nhau; khi các tấm được hiển thị liên tiếp, mắt ta cảm nhận được chuyển động.

```text
Hình 1        Hình 2        Hình 3
●             · ●           · · ●
              → thời gian →
```

Ví dụ, **60 FPS** nghĩa là 60 khung hình mỗi giây theo cách đếm đang dùng. FPS có thể đo tại những điểm khác nhau trong quá trình tạo và hiển thị ảnh; không mặc định số ảnh ứng dụng tạo ra bằng đúng số ảnh màn hình thực sự hiển thị. Tần số quét màn hình (Hz) cũng không phải là FPS của game.

Một lượt **cập nhật** là lúc chương trình xử lý logic, ví dụ đọc bàn phím hay tính vị trí mới. Tạo hoặc hiển thị một **frame** là việc tạo hoặc đưa hình ảnh ra màn hình. Trong một vòng game đơn giản, hai việc này thường diễn ra gần nhau, nhưng chúng không phải cùng một khái niệm: có thể cập nhật mà không mở cửa sổ, hoặc có nhiều lần xử lý logic giữa các hình ảnh. Các ví dụ dưới đây mô phỏng số liệu, không vẽ đồ họa và không đo FPS thật.

## Vì sao thời gian giữa các lượt quan trọng?

Nếu mỗi lượt luôn đi thêm một đơn vị, ứng dụng chạy nhiều lượt hơn trong một giây sẽ đi xa hơn. Nếu muốn tốc độ ổn định theo thời gian, có thể tính:

```text
quãng đường trong lượt = tốc độ mỗi giây × thời gian của lượt đó
```

Ví dụ, tốc độ 3 đơn vị/giây trong nửa giây cho quãng đường 1,5 đơn vị. Trên thực tế nhịp cập nhật có thể dao động; cách tính này không tự đảm bảo chuyển động hiển thị hoàn toàn mượt.

## Chuẩn bị

Cần `rustc` hỗ trợ edition 2024. Từ root repo, chạy `mkdir -p tmp`. Mỗi ví dụ là chương trình độc lập: chép toàn bộ code vào `tmp/frame-example.rs` rồi chạy lệnh ngay sau ví dụ. Chương trình in ra terminal, không mở cửa sổ và không dùng Bevy.

## Ví dụ 1 — Chuỗi hình được mô phỏng bằng chữ

Mục đích: hình dung mỗi dòng là nội dung của một hình trong chuỗi; đây không phải ảnh thật được hiển thị nối tiếp.

```rust
fn main() {
    println!("hinh 1: O..");
    println!("hinh 2: .O.");
    println!("hinh 3: ..O");
}
```

Chạy: `rustc --edition 2024 tmp/frame-example.rs -o tmp/frame-example && ./tmp/frame-example`. Kết quả dự kiến: ba dòng với `O` lần lượt sang phải.

**Thử lỗi compiler:** xóa dấu đóng ngoặc của một lệnh `println!`; compiler báo lỗi cú pháp.

## Ví dụ 2 — Di chuyển một lượng cố định mỗi lượt

Mục đích: so sánh quãng đường sau một giây khi giả định có 30 hoặc 60 lượt cập nhật và mỗi lượt đi 1 đơn vị.

```rust
fn main() {
    let distance_at_30_updates = 30 * 1;
    let distance_at_60_updates = 60 * 1;
    println!("{} {}", distance_at_30_updates, distance_at_60_updates);
}
```

Chạy: `rustc --edition 2024 tmp/frame-example.rs -o tmp/frame-example && ./tmp/frame-example`. Kết quả dự kiến: `30 60`. Vật chạy nhanh gấp đôi khi số lượt tăng gấp đôi. Đây là sai lệch hành vi có thể xảy ra lúc chạy, không phải lỗi compiler.

**Thử lỗi compiler:** thay `30` bằng `"30"`; không thể nhân chuỗi với số nguyên theo cách này.

## Ví dụ 3 — Tính theo thời gian

Mục đích: cùng tổng một giây, tổng quãng đường gần bằng nhau khi chia thời gian thành 30 hoặc 60 lượt.

```rust
fn main() {
    let speed = 3.0;
    let mut distance_30 = 0.0;
    let mut distance_60 = 0.0;

    for _ in 0..30 {
        distance_30 += speed * (1.0 / 30.0);
    }

    for _ in 0..60 {
        distance_60 += speed * (1.0 / 60.0);
    }

    println!("{distance_30:.2} {distance_60:.2}");
}
```

Chạy: `rustc --edition 2024 tmp/frame-example.rs -o tmp/frame-example && ./tmp/frame-example`. Kết quả dự kiến: `3.00 3.00`. Hai kết quả được làm tròn khi in; cách biểu diễn số có thể tạo chênh lệch rất nhỏ.

**Thử lỗi compiler:** xóa `mut` khỏi `distance_30`; compiler không cho cộng dồn vào biến bất biến.

## Liên hệ

- [[Knowledge/Bevy/Update|Update]]: giai đoạn cập nhật thường xuyên; ví dụ trong note đó cho thấy có thể cập nhật mà không vẽ hình.
- [[Knowledge/Bevy/Time|Time]]: cung cấp thông tin thời gian để tính lượng dịch chuyển giữa các lượt.
- [[Knowledge/Rust/f32|f32]]: giải thích số dấu phẩy động và sai số biểu diễn có thể gặp khi tính thời gian hoặc vị trí.

## Kiểm tra

Đã biên dịch và chạy cả ba ví dụ bằng `rustc`; kết quả đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/frame-example.rs`. Các ví dụ không đo FPS, tốc độ quét hay hình ảnh của game thật.

## Tự kiểm tra

1. Frame là gì? Vì sao một hình đứng yên không đủ để thấy chuyển động?
2. Vì sao đi thêm một khoảng cố định mỗi lượt có thể khiến tốc độ thay đổi theo nhịp cập nhật?
3. Ứng dụng có thể cập nhật mà không hiển thị khung hình không? Nêu một ví dụ.
