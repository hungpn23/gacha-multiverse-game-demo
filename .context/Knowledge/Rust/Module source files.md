---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/rust
---
# Module source files

**Mức độ:** Chưa đánh giá.

## Khi dùng

Khai báo `mod scene;` trong `main.rs` yêu cầu Rust đọc phần thân của module `scene` từ `scene.rs` hoặc `scene/mod.rs`. Cả hai cách đều cho tên `scene`. Khi file đó khai báo `mod coins;`, module con nằm tại `scene/coins.rs` hoặc `scene/coins/mod.rs`. Chọn một vị trí cho phần thân của mỗi module. [Rust Reference – Module source filenames](https://doc.rust-lang.org/reference/items/modules.html#module-source-filenames)

Dùng thư mục khi một nhóm có vài phần cần đọc và sửa riêng. Ví dụ trong game, phần dựng coin và đếm coin có thể nằm trong `scene/coins.rs`, còn phần đăng ký chạy những hàm đó nằm ở file chính của `scene`.

## Ví dụ — Tách hiển thị số coin

Cần `rustc` hỗ trợ edition 2024. Từ thư mục gốc dự án, tạo thư mục bằng `mkdir -p tmp/module-source-files/scene`. Chép từng đoạn vào file được ghi phía trên nó.

`tmp/module-source-files/main.rs`

```rust
mod scene;

fn main() {
    println!("{}", scene::coin_label());
}
```

`tmp/module-source-files/scene/mod.rs`

```rust
mod coins;

pub fn coin_label() -> String {
    coins::format_count(3)
}
```

`tmp/module-source-files/scene/coins.rs`

```rust
pub fn format_count(count: u32) -> String {
    format!("Coin: {count}")
}
```

Chạy từ thư mục gốc bằng `rustc --edition 2024 tmp/module-source-files/main.rs -o tmp/module-source-files/demo && ./tmp/module-source-files/demo`. Chương trình in `Coin: 3`. Ví dụ dùng số cố định để minh họa cách chia file. Trong game, số này đến từ lượt chơi và được cập nhật khi nhân vật nhặt coin.

## Thử lỗi compiler

- Đổi tên `scene/coins.rs` thành `scene/count.rs` và chạy lại. Rust báo `E0583` tại `mod coins;` vì khai báo đang yêu cầu một file nguồn cho tên `coins`. Đổi file về tên cũ trước khi thử bước kế tiếp.
- Copy `scene/mod.rs` thành `scene.rs` cạnh `main.rs`. Rust báo `E0761` vì nó tìm thấy hai file cùng khai báo phần thân của `scene`. Xóa bản `scene/mod.rs` của ví dụ để thử cách đặt `scene.rs` cạnh `scene/`, rồi chạy lại lệnh trên.

## Liên hệ

- [[Knowledge/Rust/Module|Module]] giải thích `mod` và cách nhóm tên. Ví dụ trong note này tiếp nối ví dụ khai báo module ngay trong file.
- [[Knowledge/Rust/Visibility|Visibility]] giải thích vì sao `main.rs` gọi được `scene::coin_label` và file chính của `scene` gọi được `coins::format_count`.
- [[Knowledge/Rust/Path|Path]] giải thích đường dẫn `scene::coin_label` khi gọi hàm từ `main.rs`.
